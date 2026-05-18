import {
  Alert,
  Button,
  Card,
  Descriptions,
  Empty,
  Grid,
  Input,
  InputNumber,
  Message,
  Select,
  Space,
  Statistic,
  Table,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconPrinter, IconRefresh } from '@arco-design/web-react/icon';
import { useEffect, useMemo, useState } from 'react';
import {
  createPrintJob,
  getPrintJob,
  getPrinterCapabilities,
  getPrinters,
  getTemplates,
} from '../api/client';
import {
  buildPaperOptions,
  createFallbackPaper,
  findPaperById,
  paperLabel,
  paperSizeKey,
  rotatedPaperSize,
  toSupportedDpi,
} from '../api/printerPaper';
import type {
  LabelTemplate,
  PrintJobStatus,
  PrintJobStatusResponse,
  PrinterCapabilities,
  PrinterInfo,
  PrinterPaper,
  PrintSubmitMode,
} from '../api/types';

const { Paragraph, Text } = Typography;

const defaultDataText = JSON.stringify(
  [
    {
      assetCode: 'FA-2026-0001',
      assetName: 'ThinkPad X1',
      department: 'IT 部门',
    },
    {
      assetCode: 'FA-2026-0002',
      assetName: '显示器 27 寸',
      department: '财务部',
    },
  ],
  null,
  2,
);

const defaultPaper = createFallbackPaper(50, 30);

const jobStatusText: Record<PrintJobStatus, string> = {
  queued: '排队中',
  rendering: '渲染中',
  spooling: '写入队列',
  printing: '打印中',
  completed: '已完成',
  failed: '失败',
  cancelled: '已取消',
};

const jobStatusColor: Record<PrintJobStatus, string> = {
  queued: 'gray',
  rendering: 'arcoblue',
  spooling: 'arcoblue',
  printing: 'blue',
  completed: 'green',
  failed: 'red',
  cancelled: 'orange',
};

export function BatchPrint() {
  const [templates, setTemplates] = useState<LabelTemplate[]>([]);
  const [printers, setPrinters] = useState<PrinterInfo[]>([]);
  const [capabilities, setCapabilities] = useState<PrinterCapabilities | null>(null);
  const [templateId, setTemplateId] = useState('asset-50x30');
  const [printerName, setPrinterName] = useState('');
  const [paperId, setPaperId] = useState(defaultPaper.id);
  const [copies, setCopies] = useState(1);
  const [renderDpi, setRenderDpi] = useState<203 | 300 | 600>(203);
  const [submitMode, setSubmitMode] = useState<PrintSubmitMode>('monochromeOnly');
  const [dataText, setDataText] = useState(defaultDataText);
  const [loading, setLoading] = useState(false);
  const [loadingCapabilities, setLoadingCapabilities] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [lastJob, setLastJob] = useState<PrintJobStatusResponse | null>(null);

  const selectedTemplate = templates.find((template) => template.id === templateId);
  const templateRotation = selectedTemplate?.layout.rotation ?? 0;
  const recommendedPaper = useMemo(() => {
    if (!selectedTemplate) {
      return defaultPaper;
    }
    const settings = selectedTemplate.printSettings;
    if (settings?.paperWidthMm && settings.paperHeightMm) {
      return {
        id: settings.paperId || paperSizeKey(settings.paperWidthMm, settings.paperHeightMm),
        name: settings.paperName || '模板默认纸张',
        widthMm: settings.paperWidthMm,
        heightMm: settings.paperHeightMm,
        source: 'template',
      };
    }
    const rotated = rotatedPaperSize(
      selectedTemplate.size.widthMm,
      selectedTemplate.size.heightMm,
      templateRotation,
    );
    return {
      ...createFallbackPaper(rotated.widthMm, rotated.heightMm),
      source: 'template',
    };
  }, [selectedTemplate, templateRotation]);
  const paperOptions = useMemo(
    () => uniquePaperOptions([...buildPaperOptions(capabilities, recommendedPaper), recommendedPaper]),
    [capabilities, recommendedPaper],
  );
  const selectedPaper = findPaperById(paperOptions, paperId) ?? recommendedPaper;
  const templatePrintSettings = selectedTemplate?.printSettings;
  const parsedData = useMemo(() => parseBatchData(dataText), [dataText]);
  const totalLabels = parsedData.ok ? parsedData.items.length * copies : 0;
  const selectedPrinter = printers.find((printer) => printer.name === printerName);
  const printerError = printerBlockedMessage(selectedPrinter);

  useEffect(() => {
    void loadInitial();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 首次进入批量页只加载模板和打印机，后续由用户刷新或选择变化触发。
  }, []);

  useEffect(() => {
    if (!printerName) {
      setCapabilities(null);
      return;
    }
    void loadCapabilities(printerName);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 打印机名变化时读取驱动能力，函数本身读取最新状态但不作为触发源。
  }, [printerName]);

  useEffect(() => {
    if (!selectedTemplate) {
      return;
    }
    const settings = selectedTemplate.printSettings;
    const settingsPrinterName = settings?.printerName?.trim();
    if (settingsPrinterName) {
      setPrinterName(settingsPrinterName);
    }
    setRenderDpi(toSupportedDpi(settings?.dpi ?? selectedTemplate.size.dpi, 203));
    setPaperId(recommendedPaper.id);
  }, [recommendedPaper.id, selectedTemplate]);

  async function loadInitial() {
    setLoading(true);
    try {
      const [templateResponse, printerResponse] = await Promise.all([getTemplates(), getPrinters()]);
      setTemplates(templateResponse.items);
      setPrinters(printerResponse.items);
      const nextTemplate = templateResponse.items.find((template) => template.id === templateId)
        ?? templateResponse.items[0];
      if (nextTemplate) {
        setTemplateId(nextTemplate.id);
      }
      const defaultPrinter = printerResponse.items.find((printer) => printer.isDefault)
        ?? printerResponse.items[0];
      if (defaultPrinter) {
        setPrinterName((current) => current || defaultPrinter.name);
      }
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取批量打印基础数据失败');
    } finally {
      setLoading(false);
    }
  }

  async function loadCapabilities(nextPrinterName: string) {
    setLoadingCapabilities(true);
    try {
      const response = await getPrinterCapabilities(nextPrinterName);
      setCapabilities(response);
      setRenderDpi(toSupportedDpi(response.dpi.x, renderDpi));
    } catch (error) {
      setCapabilities(null);
      Message.warning(error instanceof Error ? error.message : '读取打印机纸张失败，已使用模板纸张');
    } finally {
      setLoadingCapabilities(false);
    }
  }

  async function submitBatchPrint() {
    if (!selectedTemplate) {
      Message.warning('请先选择模板');
      return;
    }
    if (!printerName.trim()) {
      Message.warning('请先选择打印机');
      return;
    }
    if (printerError) {
      Message.error(printerError);
      return;
    }
    if (!parsedData.ok) {
      Message.error(parsedData.message);
      return;
    }

    setSubmitting(true);
    try {
      const job = await createPrintJob({
        printerName,
        templateId: selectedTemplate.id,
        copies,
        data: parsedData.items,
        options: {
          debugGrid: false,
          dpi: renderDpi,
          paper: {
            widthMm: selectedPaper.widthMm,
            heightMm: selectedPaper.heightMm,
          },
          rotation: selectedTemplate.layout.rotation,
          mirrorX: selectedTemplate.layout.mirrorX,
          mirrorY: selectedTemplate.layout.mirrorY,
          scaleX: templatePrintSettings?.scaleX,
          scaleY: templatePrintSettings?.scaleY,
          placement: templatePrintSettings?.placement,
          offsetXmm: templatePrintSettings?.offsetXmm,
          offsetYmm: templatePrintSettings?.offsetYmm,
          submitMode,
        },
      });
      Message.success(`批量打印任务已提交：${job.jobId}`);
      await refreshJob(job.jobId);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '提交批量打印失败');
    } finally {
      setSubmitting(false);
    }
  }

  async function refreshJob(jobId = lastJob?.jobId) {
    if (!jobId) {
      return;
    }
    try {
      const response = await getPrintJob(jobId);
      setLastJob(response);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取任务状态失败');
    }
  }

  return (
    <Space direction="vertical" className="page-stack">
      <Alert
        type="info"
        title="批量打印"
        content="粘贴 JSON 对象数组后，每一项会绑定到模板变量并按顺序打印；打印份数表示每条数据打印几份。"
      />
      <Grid.Row gutter={[16, 16]}>
        <Grid.Col xs={24} xl={9}>
          <Card title="打印设置" className="batch-panel">
            <Space direction="vertical" className="page-stack">
              <Select
                value={templateId || undefined}
                placeholder="选择模板"
                loading={loading}
                onChange={(value) => setTemplateId(String(value))}
              >
                {templates.map((template) => (
                  <Select.Option key={template.id} value={template.id}>
                    {template.name}（{template.size.widthMm} x {template.size.heightMm}mm）
                  </Select.Option>
                ))}
              </Select>
              <Select
                value={printerName || undefined}
                placeholder="选择打印机"
                loading={loading}
                onChange={(value) => setPrinterName(String(value))}
              >
                {printers.map((printer) => (
                  <Select.Option key={printer.name} value={printer.name}>
                    {printer.name}{printer.isDefault ? '（默认）' : ''}
                  </Select.Option>
                ))}
              </Select>
              {selectedPrinter ? (
                <Space wrap>
                  <Tag color={printerStatusColor(selectedPrinter.status)}>
                    状态：{printerStatusText(selectedPrinter.status)}
                  </Tag>
                  {printerError ? <Text type="warning">{printerError}</Text> : null}
                </Space>
              ) : null}
              <Select
                value={selectedPaper.id}
                placeholder="选择纸张"
                loading={loadingCapabilities}
                onChange={(value) => setPaperId(String(value))}
              >
                {paperOptions.map((paper) => (
                  <Select.Option key={paper.id} value={paper.id}>
                    {paperLabel(paper)}
                  </Select.Option>
                ))}
              </Select>
              <Grid.Row gutter={12}>
                <Grid.Col span={12}>
                  <InputNumber
                    value={copies}
                    min={1}
                    max={999}
                    precision={0}
                    prefix="每条份数"
                    onChange={(value) => setCopies(Math.max(1, Number(value ?? 1)))}
                  />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Select
                    value={renderDpi}
                    onChange={(value) => setRenderDpi(toSupportedDpi(value, renderDpi))}
                  >
                    <Select.Option value={203}>203 DPI</Select.Option>
                    <Select.Option value={300}>300 DPI</Select.Option>
                    <Select.Option value={600}>600 DPI</Select.Option>
                  </Select>
                </Grid.Col>
              </Grid.Row>
              <Select
                value={submitMode}
                onChange={(value) => setSubmitMode(value as PrintSubmitMode)}
              >
                <Select.Option value="monochromeOnly">仅黑白线段（稳定推荐）</Select.Option>
                <Select.Option value="bitmapOnly">仅位图（部分驱动易白纸）</Select.Option>
                <Select.Option value="compatibility">诊断混合模式</Select.Option>
                <Select.Option value="chromiumBitmap">Chromium 位图打印（实验）</Select.Option>
              </Select>
              <Space>
                <Button icon={<IconRefresh />} loading={loading} onClick={() => void loadInitial()}>
                  刷新
                </Button>
                <Button
                  type="primary"
                  icon={<IconPrinter />}
                  loading={submitting}
                  disabled={!parsedData.ok || Boolean(printerError)}
                  onClick={() => void submitBatchPrint()}
                >
                  提交批量打印
                </Button>
              </Space>
            </Space>
          </Card>
          <Card title="任务摘要" className="batch-panel">
            <Grid.Row gutter={[12, 12]}>
              <Grid.Col span={8}>
                <Statistic title="数据条数" value={parsedData.ok ? parsedData.items.length : 0} />
              </Grid.Col>
              <Grid.Col span={8}>
                <Statistic title="每条份数" value={copies} />
              </Grid.Col>
              <Grid.Col span={8}>
                <Statistic title="总标签数" value={totalLabels} />
              </Grid.Col>
            </Grid.Row>
            <Descriptions
              column={1}
              style={{ marginTop: 12 }}
              data={[
                { label: '模板', value: selectedTemplate?.name ?? '-' },
                { label: '纸张', value: paperLabel(selectedPaper) },
                { label: 'DPI', value: renderDpi },
                { label: '提交模式', value: submitModeText(submitMode) },
              ]}
            />
          </Card>
        </Grid.Col>
        <Grid.Col xs={24} xl={15}>
          <Card title="批量数据" className="batch-panel">
            <Paragraph type="secondary">
              支持 JSON 对象数组；也可以输入单个对象，系统会自动当作 1 条数据处理。变量名需要和模板参数或绑定字段一致。
            </Paragraph>
            <Input.TextArea
              value={dataText}
              className="batch-data-textarea"
              autoSize={{ minRows: 18, maxRows: 28 }}
              onChange={setDataText}
            />
            <Space wrap style={{ marginTop: 12 }}>
              <Tag color={parsedData.ok ? 'green' : 'red'}>
                {parsedData.ok ? `已解析 ${parsedData.items.length} 条` : parsedData.message}
              </Tag>
              <Tag color="blue">预计输出 {totalLabels} 张标签</Tag>
            </Space>
          </Card>
          <Card title="数据预览" className="batch-panel">
            <Table
              rowKey="__index"
              pagination={false}
              noDataElement={<Empty description="暂无可预览数据" />}
              data={parsedData.ok ? previewRows(parsedData.items) : []}
              columns={[
                { title: '#', dataIndex: '__index', width: 64 },
                { title: '数据', dataIndex: '__summary' },
              ]}
            />
          </Card>
          <Card title="最近任务" className="batch-panel">
            {lastJob ? (
              <Space direction="vertical" className="page-stack">
                <Space wrap>
                  <Tag color={jobStatusColor[lastJob.status]}>{jobStatusText[lastJob.status]}</Tag>
                  <Tag color="blue">{lastJob.jobId}</Tag>
                  <Button size="mini" onClick={() => void refreshJob()}>
                    刷新状态
                  </Button>
                </Space>
                <Descriptions
                  column={2}
                  data={[
                    { label: '打印机', value: lastJob.printerName ?? '-' },
                    { label: '进度', value: `${lastJob.progress.printed}/${lastJob.progress.total}` },
                    { label: '已渲染', value: lastJob.progress.rendered },
                    { label: '更新时间', value: lastJob.updatedAt ?? '-' },
                  ]}
                />
                {lastJob.message ? <Text type="secondary">{lastJob.message}</Text> : null}
              </Space>
            ) : (
              <Empty description="提交批量任务后会显示最近一次任务状态" />
            )}
          </Card>
        </Grid.Col>
      </Grid.Row>
    </Space>
  );
}

function parseBatchData(value: string):
  | { ok: true; items: Array<Record<string, unknown>> }
  | { ok: false; message: string } {
  try {
    const parsed = JSON.parse(value) as unknown;
    if (Array.isArray(parsed)) {
      if (parsed.length === 0) {
        return { ok: false, message: '数据数组不能为空' };
      }
      if (!parsed.every(isPlainRecord)) {
        return { ok: false, message: '数组中的每一项都必须是 JSON 对象' };
      }
      return { ok: true, items: parsed };
    }
    if (isPlainRecord(parsed)) {
      return { ok: true, items: [parsed] };
    }
    return { ok: false, message: '批量数据必须是 JSON 对象或对象数组' };
  } catch {
    return { ok: false, message: 'JSON 格式有误' };
  }
}

function previewRows(items: Array<Record<string, unknown>>) {
  return items.slice(0, 20).map((item, index) => ({
    __index: index + 1,
    __summary: JSON.stringify(item),
  }));
}

function isPlainRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function uniquePaperOptions(papers: PrinterPaper[]) {
  const result = new Map<string, PrinterPaper>();
  papers.forEach((paper) => {
    const key = `${paper.id}_${paperSizeKey(paper.widthMm, paper.heightMm)}`;
    if (!result.has(key)) {
      result.set(key, paper);
    }
  });
  return [...result.values()];
}

function printerBlockedMessage(printer: PrinterInfo | undefined) {
  if (!printer) {
    return '';
  }
  if (printer.status === 'paused') {
    return `打印机“${printer.name}”已暂停，请先恢复 Windows 打印队列。`;
  }
  if (printer.status === 'offline') {
    return `打印机“${printer.name}”离线，请检查连接和电源。`;
  }
  if (printer.status === 'error') {
    return `打印机“${printer.name}”处于错误状态，请先处理队列或设备错误。`;
  }
  return '';
}

function printerStatusText(status: PrinterInfo['status']) {
  const textMap: Record<PrinterInfo['status'], string> = {
    ready: '就绪',
    paused: '暂停',
    printing: '打印中',
    offline: '离线',
    error: '错误',
    unknown: '未知',
  };
  return textMap[status];
}

function printerStatusColor(status: PrinterInfo['status']) {
  const colorMap: Record<PrinterInfo['status'], string> = {
    ready: 'green',
    paused: 'orange',
    printing: 'arcoblue',
    offline: 'red',
    error: 'red',
    unknown: 'gray',
  };
  return colorMap[status];
}

function submitModeText(mode: PrintSubmitMode) {
  const textMap: Record<PrintSubmitMode, string> = {
    monochromeOnly: '仅黑白线段',
    bitmapOnly: '仅位图',
    compatibility: '诊断混合模式',
    chromiumBitmap: 'Chromium 位图打印',
  };
  return textMap[mode];
}
