import type {
  CreatePrintJobRequest,
  CreatePrintJobResponse,
  AiSettingsResponse,
  ClearPrintHistoryResponse,
  ClearPrinterQueueResponse,
  HealthResponse,
  GenerateTemplateRequest,
  GenerateTemplateResponse,
  LabelTemplate,
  OpenPrinterDialogResponse,
  PrintHistoryResponse,
  PrintJobStatusResponse,
  PrinterCalibration,
  PrinterCapabilities,
  PrinterListResponse,
  RenderExportResponse,
  ServiceOverviewResponse,
  TemplateExportResponse,
  TemplateImportResponse,
  TemplateListResponse,
  TemplatePreviewRequest,
  TemplatePreviewResponse,
  UpdateAiSettingsRequest,
  UrlSchemeStatus,
} from './types';

const baseUrl = 'http://127.0.0.1:17888/api/v1';

export async function getHealth(): Promise<HealthResponse> {
  const response = await fetch(`${baseUrl}/health`);
  if (!response.ok) {
    throw new Error(`健康检查失败：${response.status}`);
  }
  return response.json() as Promise<HealthResponse>;
}

export async function getServiceOverview(): Promise<ServiceOverviewResponse> {
  const response = await fetch(`${baseUrl}/service/overview`);
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `读取服务总览失败：${response.status}`));
  }
  return response.json() as Promise<ServiceOverviewResponse>;
}

export async function getPrinters(): Promise<PrinterListResponse> {
  const response = await fetch(`${baseUrl}/printers`);
  if (!response.ok) {
    throw new Error(`读取打印机失败：${response.status}`);
  }
  return response.json() as Promise<PrinterListResponse>;
}

export async function getPrinterCapabilities(printerName: string): Promise<PrinterCapabilities> {
  const response = await fetch(`${baseUrl}/printers/${encodeURIComponent(printerName)}/capabilities`);
  if (!response.ok) {
    throw new Error(`读取打印机能力失败：${response.status}`);
  }
  return response.json() as Promise<PrinterCapabilities>;
}

export async function clearPrinterQueue(printerName: string): Promise<ClearPrinterQueueResponse> {
  const response = await fetch(`${baseUrl}/printers/${encodeURIComponent(printerName)}/queue/clear`, {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `清空打印队列失败：${response.status}`));
  }
  return response.json() as Promise<ClearPrinterQueueResponse>;
}

export async function openPrinterPreferences(
  printerName: string,
): Promise<OpenPrinterDialogResponse> {
  const response = await fetch(`${baseUrl}/printers/${encodeURIComponent(printerName)}/preferences/open`, {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `打开打印首选项失败：${response.status}`));
  }
  return response.json() as Promise<OpenPrinterDialogResponse>;
}

export async function openPrinterProperties(
  printerName: string,
): Promise<OpenPrinterDialogResponse> {
  const response = await fetch(`${baseUrl}/printers/${encodeURIComponent(printerName)}/properties/open`, {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `打开打印机属性失败：${response.status}`));
  }
  return response.json() as Promise<OpenPrinterDialogResponse>;
}

export async function getTemplates(): Promise<TemplateListResponse> {
  const response = await fetch(`${baseUrl}/templates`);
  if (!response.ok) {
    throw new Error(`读取模板失败：${response.status}`);
  }
  return response.json() as Promise<TemplateListResponse>;
}

export async function exportTemplates(): Promise<TemplateExportResponse> {
  const response = await fetch(`${baseUrl}/templates/export`);
  if (!response.ok) {
    throw new Error(`导出模板失败：${response.status}`);
  }
  return response.json() as Promise<TemplateExportResponse>;
}

export async function exportTemplate(templateId: string): Promise<TemplateExportResponse> {
  const response = await fetch(`${baseUrl}/templates/${encodeURIComponent(templateId)}/export`);
  if (!response.ok) {
    throw new Error(`导出模板失败：${response.status}`);
  }
  return response.json() as Promise<TemplateExportResponse>;
}

export async function importTemplates(
  templates: LabelTemplate[],
  overwrite = true,
): Promise<TemplateImportResponse> {
  const response = await fetch(`${baseUrl}/templates/import`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ templates, overwrite }),
  });
  if (!response.ok) {
    throw new Error(`导入模板失败：${response.status}`);
  }
  return response.json() as Promise<TemplateImportResponse>;
}

export async function createTemplate(template: LabelTemplate): Promise<LabelTemplate> {
  const response = await fetch(`${baseUrl}/templates`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(template),
  });
  if (!response.ok) {
    throw new Error(`新建模板失败：${response.status}`);
  }
  return response.json() as Promise<LabelTemplate>;
}

export async function getUrlSchemeStatus(): Promise<UrlSchemeStatus> {
  const response = await fetch(`${baseUrl}/service/url-scheme`);
  if (!response.ok) {
    throw new Error(`读取 URL Scheme 状态失败：${response.status}`);
  }
  return response.json() as Promise<UrlSchemeStatus>;
}

export async function registerUrlScheme(): Promise<UrlSchemeStatus> {
  const response = await fetch(`${baseUrl}/service/url-scheme/register`, {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error(`注册 URL Scheme 失败：${response.status}`);
  }
  return response.json() as Promise<UrlSchemeStatus>;
}

export async function unregisterUrlScheme(): Promise<UrlSchemeStatus> {
  const response = await fetch(`${baseUrl}/service/url-scheme/unregister`, {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error(`注销 URL Scheme 失败：${response.status}`);
  }
  return response.json() as Promise<UrlSchemeStatus>;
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

export async function deleteTemplate(templateId: string): Promise<void> {
  const response = await fetch(`${baseUrl}/templates/${encodeURIComponent(templateId)}`, {
    method: 'DELETE',
  });
  if (!response.ok) {
    throw new Error(`删除模板失败：${response.status}`);
  }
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
    throw new Error(await responseErrorMessage(response, `预览模板失败：${response.status}`));
  }
  return response.json() as Promise<TemplatePreviewResponse>;
}

export async function exportRenderedPng(
  request: TemplatePreviewRequest,
): Promise<RenderExportResponse> {
  const response = await fetch(`${baseUrl}/templates/render/export`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `导出最终 PNG 失败：${response.status}`));
  }
  return response.json() as Promise<RenderExportResponse>;
}

export async function getCalibration(
  printerName: string,
  paperKey: string,
  dpi: number,
): Promise<PrinterCalibration> {
  const search = new URLSearchParams({
    printerName,
    paperKey,
    dpi: String(dpi),
  });
  const response = await fetch(`${baseUrl}/calibrations?${search.toString()}`);
  if (!response.ok) {
    throw new Error(`读取校准参数失败：${response.status}`);
  }
  return response.json() as Promise<PrinterCalibration>;
}

export async function saveCalibration(
  calibration: PrinterCalibration,
): Promise<PrinterCalibration> {
  const response = await fetch(`${baseUrl}/calibrations`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(calibration),
  });
  if (!response.ok) {
    throw new Error(`保存校准参数失败：${response.status}`);
  }
  return response.json() as Promise<PrinterCalibration>;
}

export async function getPrintHistory(page = 1, pageSize = 20): Promise<PrintHistoryResponse> {
  const search = new URLSearchParams({
    page: String(page),
    pageSize: String(pageSize),
  });
  const response = await fetch(`${baseUrl}/print/history?${search.toString()}`);
  if (!response.ok) {
    throw new Error(`读取打印历史失败：${response.status}`);
  }
  return response.json() as Promise<PrintHistoryResponse>;
}

export async function reprintHistory(historyId: number): Promise<CreatePrintJobResponse> {
  const response = await fetch(`${baseUrl}/print/history/${historyId}/reprint`, {
    method: 'POST',
  });
  if (!response.ok) {
    throw new Error(`重打任务失败：${response.status}`);
  }
  return response.json() as Promise<CreatePrintJobResponse>;
}

export async function deletePrintHistory(historyId: number): Promise<void> {
  const response = await fetch(`${baseUrl}/print/history/${historyId}`, {
    method: 'DELETE',
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `删除打印历史失败：${response.status}`));
  }
}

export async function clearPrintHistory(): Promise<ClearPrintHistoryResponse> {
  const response = await fetch(`${baseUrl}/print/history`, {
    method: 'DELETE',
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `清空打印历史失败：${response.status}`));
  }
  return response.json() as Promise<ClearPrintHistoryResponse>;
}

export async function createPrintJob(
  request: CreatePrintJobRequest,
): Promise<CreatePrintJobResponse> {
  const response = await fetch(`${baseUrl}/print/jobs`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `创建打印任务失败：${response.status}`));
  }
  return response.json() as Promise<CreatePrintJobResponse>;
}

export async function getPrintJob(jobId: string): Promise<PrintJobStatusResponse> {
  const response = await fetch(`${baseUrl}/print/jobs/${encodeURIComponent(jobId)}`);
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `读取打印任务失败：${response.status}`));
  }
  return response.json() as Promise<PrintJobStatusResponse>;
}

export async function printGdiSelfTest(
  request: { printerName: string; paper: { widthMm: number; heightMm: number } },
): Promise<CreatePrintJobResponse> {
  const response = await fetch(`${baseUrl}/print/gdi-self-test`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) {
    throw new Error(await responseErrorMessage(response, `提交 GDI 自检页失败：${response.status}`));
  }
  return response.json() as Promise<CreatePrintJobResponse>;
}

export async function generateTemplate(
  request: GenerateTemplateRequest,
): Promise<GenerateTemplateResponse> {
  const response = await fetch(`${baseUrl}/ai/templates/generate`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) {
    throw new Error(`生成模板失败：${response.status}`);
  }
  return response.json() as Promise<GenerateTemplateResponse>;
}

export async function getAiSettings(): Promise<AiSettingsResponse> {
  const response = await fetch(`${baseUrl}/ai/settings`);
  if (!response.ok) {
    throw new Error(`读取 AI 设置失败：${response.status}`);
  }
  return response.json() as Promise<AiSettingsResponse>;
}

export async function saveAiSettings(
  request: UpdateAiSettingsRequest,
): Promise<AiSettingsResponse> {
  const response = await fetch(`${baseUrl}/ai/settings`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(request),
  });
  if (!response.ok) {
    throw new Error(`保存 AI 设置失败：${response.status}`);
  }
  return response.json() as Promise<AiSettingsResponse>;
}

async function responseErrorMessage(response: Response, fallback: string) {
  try {
    const payload = (await response.json()) as { error?: { message?: string; code?: string } };
    const message = payload.error?.message;
    const code = payload.error?.code;
    if (message && code) {
      return `${message}（${code}）`;
    }
    if (message) {
      return message;
    }
  } catch {
    // 旧接口或网关错误可能不是 JSON，这里保留调用方原始状态码。
  }
  return fallback;
}
