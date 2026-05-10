export interface HealthResponse {
  ok: boolean;
  version: string;
  app: string;
  serverTime: string;
}

export interface PrinterInfo {
  name: string;
  isDefault: boolean;
  driverName: string;
  portName: string;
  status: 'ready' | 'paused' | 'printing' | 'offline' | 'error' | 'unknown';
}

export interface PrinterListResponse {
  items: PrinterInfo[];
}
