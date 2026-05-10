import type { HealthResponse, PrinterListResponse } from './types';

const baseUrl = 'http://127.0.0.1:17888/api/v1';

export async function getHealth(): Promise<HealthResponse> {
  const response = await fetch(`${baseUrl}/health`);
  if (!response.ok) {
    throw new Error(`健康检查失败：${response.status}`);
  }
  return response.json() as Promise<HealthResponse>;
}

export async function getPrinters(): Promise<PrinterListResponse> {
  const response = await fetch(`${baseUrl}/printers`);
  if (!response.ok) {
    throw new Error(`读取打印机失败：${response.status}`);
  }
  return response.json() as Promise<PrinterListResponse>;
}
