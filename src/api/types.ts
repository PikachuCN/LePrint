export interface HealthResponse {
  ok: boolean;
  version: string;
  app: string;
  serverTime: string;
}

export interface UrlSchemeStatus {
  scheme: string;
  deepLink: string;
  registered: boolean;
  commandMatchesCurrentExecutable: boolean;
  command?: string;
  expectedCommand?: string;
  executablePath?: string;
  supported: boolean;
}

export interface PrinterInfo {
  name: string;
  isDefault: boolean;
  driverName: string;
  portName: string;
  status: 'ready' | 'paused' | 'printing' | 'offline' | 'error' | 'unknown';
  statusFlags: string[];
  statusMessages: string[];
  queueJobCount: number;
}

export interface ServiceOverviewResponse {
  service: {
    version: string;
    baseUrl: string;
    host: string;
    port: number;
    portable: boolean;
    singleExe: boolean;
    webview: string;
    platform: string;
    startedAt: string;
    serverTime: string;
  };
  printers: {
    total: number;
    ready: number;
    warning: number;
    offline: number;
    defaultPrinter?: string;
    abnormal: PrinterDiagnostic[];
  };
  printerQueue: {
    totalJobs: number;
    errorJobs: number;
    pausedJobs: number;
    printingJobs: number;
    blockedJobs: number;
    activeLeprintJobs: number;
    jobs: PrinterQueueJob[];
    readError?: string;
  };
  history: {
    todayTotal: number;
    todayCompleted: number;
    todayFailed: number;
    todayCancelled: number;
    successRate: number;
    recentFailures: PrintHistoryItem[];
  };
  templates: {
    total: number;
    structured: number;
    html: number;
    withPrintSettings: number;
  };
}

export type PrinterDiagnostic = PrinterInfo;

export interface PrinterQueueJob {
  printerName: string;
  jobId: number;
  documentName: string;
  status: PrinterQueueJobStatus;
  statusFlags: string[];
  statusMessages: string[];
  statusText?: string;
  totalPages: number;
  pagesPrinted: number;
  leprintJobId?: string;
}

export type PrinterQueueJobStatus =
  | 'queued'
  | 'spooling'
  | 'printing'
  | 'paused'
  | 'blocked'
  | 'error'
  | 'completed'
  | 'deleting'
  | 'unknown';

export interface PrinterListResponse {
  items: PrinterInfo[];
}

export interface PrinterDpi {
  x: number;
  y: number;
}

export interface PrinterPaper {
  id: string;
  name: string;
  widthMm: number;
  heightMm: number;
  source: string;
}

export interface PrintableArea {
  leftMm: number;
  topMm: number;
  widthMm: number;
  heightMm: number;
}

export interface PrinterCapabilities {
  name: string;
  dpi: PrinterDpi;
  papers: PrinterPaper[];
  printableArea: PrintableArea;
  supportsCustomPaper: boolean;
}

export interface ClearPrinterQueueResponse {
  printerName: string;
  deleted: number;
}

export interface OpenPrinterDialogResponse {
  printerName: string;
  dialog: 'preferences' | 'properties';
}

export type TemplateMode = 'structured' | 'html';

export type TemplateParamType = 'string' | 'number' | 'date' | 'boolean' | 'object' | 'array';

export interface LabelTemplate {
  id: string;
  name: string;
  mode: TemplateMode;
  version: number;
  size: {
    widthMm: number;
    heightMm: number;
    dpi: 203 | 300 | 600;
  };
  layout: {
    marginLeftMm?: number;
    marginTopMm?: number;
    marginRightMm?: number;
    marginBottomMm?: number;
    rotation?: 0 | 90 | 180 | 270;
    mirrorX?: boolean;
    mirrorY?: boolean;
  };
  params: Array<{
    name: string;
    type: TemplateParamType;
    required: boolean;
    defaultValue?: unknown;
    description?: string;
  }>;
  components: Array<Record<string, unknown>>;
  html?: {
    content: string;
    css?: string;
  };
  printSettings?: TemplatePrintSettings;
  testData?: Array<Record<string, unknown>>;
  createdAt: string;
  updatedAt: string;
}

export interface TemplatePrintSettings {
  printerName?: string;
  paperId?: string;
  paperName?: string;
  paperWidthMm?: number;
  paperHeightMm?: number;
  dpi?: 203 | 300 | 600;
  scaleX?: number;
  scaleY?: number;
  placement?: PrintPlacement;
  offsetXmm?: number;
  offsetYmm?: number;
}

export interface TemplateListResponse {
  items: LabelTemplate[];
}

export interface TemplateExportResponse {
  app: 'LePrint' | 'label-print-server';
  schemaVersion: number;
  exportedAt: string;
  templates: LabelTemplate[];
}

export interface TemplateImportResponse {
  imported: number;
  skipped: number;
  failed: number;
  items: Array<{
    id: string;
    name: string;
    status: 'imported' | 'skipped' | 'failed';
    message?: string;
  }>;
}

export interface TemplatePreviewRequest {
  templateId: string;
  template?: LabelTemplate;
  data: Record<string, unknown>;
  options?: {
    debugGrid?: boolean;
    rotation?: 0 | 90 | 180 | 270;
    mirrorX?: boolean;
    mirrorY?: boolean;
    scaleX?: number;
    scaleY?: number;
    placement?: PrintPlacement;
    offsetXmm?: number;
    offsetYmm?: number;
    paper?: {
      widthMm: number;
      heightMm: number;
    };
    crop?: {
      xPx: number;
      yPx: number;
      widthPx: number;
      heightPx: number;
    };
  };
}

export interface TemplatePreviewResponse {
  imageFormat: 'png';
  widthPx: number;
  heightPx: number;
  dataUrl: string;
}

export interface RenderExportResponse extends TemplatePreviewResponse {
  fileName: string;
  path: string;
}

export interface PrinterCalibration {
  printerName: string;
  paperKey: string;
  dpi: 203 | 300 | 600;
  offsetXmm: number;
  offsetYmm: number;
  scaleX: number;
  scaleY: number;
  placement: PrintPlacement;
  rotation: 0 | 90 | 180 | 270;
  mirrorX: boolean;
  mirrorY: boolean;
  updatedAt: string;
}

export type PrintJobStatus =
  | 'queued'
  | 'rendering'
  | 'spooling'
  | 'printing'
  | 'completed'
  | 'failed'
  | 'cancelled';

export type PrintSubmitMode =
  | 'compatibility'
  | 'bitmapOnly'
  | 'monochromeOnly'
  | 'chromiumBitmap';

export type PrintPlacement =
  | 'topLeft'
  | 'topCenter'
  | 'topRight'
  | 'middleLeft'
  | 'center'
  | 'middleRight'
  | 'bottomLeft'
  | 'bottomCenter'
  | 'bottomRight';

export interface PrintHistoryItem {
  id: number;
  jobId: string;
  printerName: string;
  templateId?: string;
  status: PrintJobStatus;
  summaryJson: string;
  createdAt: string;
}

export interface PrintJobStatusResponse {
  jobId: string;
  status: PrintJobStatus;
  progress: {
    rendered: number;
    printed: number;
    total: number;
  };
  printerName?: string;
  createdAt?: string;
  updatedAt?: string;
  message?: string;
}

export interface CreatePrintJobResponse {
  jobId: string;
  status: PrintJobStatus;
  totalItems: number;
  copies: number;
}

export interface CreatePrintJobRequest {
  printerName: string;
  templateId?: string;
  html?: string;
  css?: string;
  copies?: number;
  data?: Array<Record<string, unknown>>;
  options?: TemplatePreviewRequest['options'] & {
    dpi?: 203 | 300 | 600;
    submitMode?: PrintSubmitMode;
    paper?: {
      widthMm: number;
      heightMm: number;
    };
  };
}

export interface PrintHistoryResponse {
  items: PrintHistoryItem[];
  page: number;
  pageSize: number;
}

export interface ClearPrintHistoryResponse {
  deleted: number;
}

export interface GenerateTemplateRequest {
  scenario: string;
  labelSize: {
    widthMm: number;
    heightMm: number;
  };
  fields: Array<{
    name: string;
    label: string;
    type: TemplateParamType;
  }>;
  requirements?: string;
}

export interface GenerateTemplateResponse {
  template: LabelTemplate;
  source: 'mock' | 'provider';
}

export interface AiSettingsResponse {
  enabled: boolean;
  baseUrl: string;
  model: string;
  hasApiKey: boolean;
  timeoutSecs: number;
}

export interface UpdateAiSettingsRequest {
  enabled: boolean;
  baseUrl: string;
  model: string;
  apiKey?: string;
  timeoutSecs?: number;
}
