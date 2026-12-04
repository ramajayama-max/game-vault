export interface DashboardSummary { gamesCount: number; backupsCount: number; storageBytes: number; recentActivityCount: number; }
export interface ActivityEntry { id: number; eventType: string; message: string; createdAt: string; status: "success" | "warning" | "error" | "info"; }
export interface DetectedGame { title: string; installPath: string; executablePath: string; detectionSource: string; confidence: "high" | "medium"; }
