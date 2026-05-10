import type {
  HealthResponse,
  LabelTemplate,
  PrinterListResponse,
  TemplateListResponse,
  TemplatePreviewRequest,
  TemplatePreviewResponse,
} from './types';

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

export async function getTemplates(): Promise<TemplateListResponse> {
  const response = await fetch(`${baseUrl}/templates`);
  if (!response.ok) {
    throw new Error(`读取模板失败：${response.status}`);
  }
  return response.json() as Promise<TemplateListResponse>;
}

export async function saveTemplate(template: LabelTemplate): Promise<LabelTemplate> {
  const response = await fetch(`${baseUrl}/templates/${encodeURIComponent(template.id)}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(template),
  });
  if (!response.ok) {
    throw new Error(`保存模板失败：${response.status}`);
  }
  return response.json() as Promise<LabelTemplate>;
}

export async function previewTemplate(
  request: TemplatePreviewRequest,
): Promise<TemplatePreviewResponse> {
  const response = await fetch(`${baseUrl}/templates/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) {
    throw new Error(`预览模板失败：${response.status}`);
  }
  return response.json() as Promise<TemplatePreviewResponse>;
}
