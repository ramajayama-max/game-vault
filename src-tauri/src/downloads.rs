use std::{fs::File, io::{Read, Write}, path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, thread};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
#[derive(Clone, Serialize)]
#[serde(rename_all="camelCase")]
pub struct DownloadItem { id:String, url:String, file_name:String, path:String, downloaded_bytes:u64, total_bytes:Option<u64>, status:String, error:Option<String> }
#[derive(Default)]
pub struct DownloadManager { items: Arc<Mutex<Vec<DownloadItem>>> }
#[tauri::command]
pub fn list_downloads(manager: State<'_, DownloadManager>) -> Vec<DownloadItem> { manager.items.lock().map(|v|v.clone()).unwrap_or_default() }
#[tauri::command]
pub fn start_download(app: AppHandle, manager: State<'_, DownloadManager>, url: String) -> Result<String,String> {
 let parsed=url::Url::parse(url.trim()).map_err(|_|"Enter a valid direct download URL".to_string())?;
 if !matches!(parsed.scheme(),"https"|"http") { return Err("Only HTTP and HTTPS downloads are supported".into()); }
 let raw=parsed.path_segments().and_then(|mut s|s.next_back()).filter(|s|!s.is_empty()).unwrap_or("download.bin");
 let safe:String=raw.chars().map(|c|if c.is_ascii_alphanumeric()||matches!(c,'.'|'-'|'_'){c}else{'_'}).collect();
 let id=NEXT_ID.fetch_add(1,Ordering::Relaxed).to_string();
 let dir=app.path().download_dir().map_err(|e|e.to_string())?.join("GameVault"); std::fs::create_dir_all(&dir).map_err(|e|format!("Create download folder: {e}"))?;
 let path:PathBuf=dir.join(format!("{id}-{safe}"));
 manager.items.lock().map_err(|_|"Download manager lock failed".to_string())?.push(DownloadItem{id:id.clone(),url:url.clone(),file_name:safe,path:path.to_string_lossy().into_owned(),downloaded_bytes:0,total_bytes:None,status:"queued".into(),error:None});
 let items=manager.items.clone();
 thread::spawn(move || {
  let update=|f:&mut dyn FnMut(&mut DownloadItem)|{if let Ok(mut list)=items.lock(){if let Some(v)=list.iter_mut().find(|v|v.id==id){f(v);}}};
  update(&mut |v|v.status="downloading".into());
  let result=(||->Result<(),String>{let client=reqwest::blocking::Client::builder().user_agent("GameVault/0.1.0").build().map_err(|e|e.to_string())?;let mut response=client.get(&url).send().map_err(|e|format!("Request failed: {e}"))?.error_for_status().map_err(|e|format!("Download response: {e}"))?;let total=response.content_length();update(&mut |v|v.total_bytes=total);let mut file=File::create(&path).map_err(|e|format!("Create download file: {e}"))?;let mut buffer=[0u8;65536];loop{let n=response.read(&mut buffer).map_err(|e|format!("Download interrupted: {e}"))?;if n==0{break;}file.write_all(&buffer[..n]).map_err(|e|format!("Write download: {e}"))?;update(&mut |v|v.downloaded_bytes+=n as u64);}file.flush().map_err(|e|e.to_string())?;Ok(())})();
  match result{Ok(())=>update(&mut |v|v.status="completed".into()),Err(e)=>{let _=std::fs::remove_file(&path);update(&mut |v|{v.status="failed".into();v.error=Some(e);});}}
 }); Ok(id)
}
