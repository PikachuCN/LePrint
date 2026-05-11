import {
  Button,
  Form,
  Grid,
  Input,
  InputNumber,
  Message,
  Select,
  Space,
  Switch,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconDownload, IconPrinter, IconRefresh, IconSave } from '@arco-design/web-react/icon';
import type { CSSProperties } from 'react';
import { useEffect, useMemo, useState } from 'react';
import {
  createPrintJob,
  exportRenderedPng,
  getCalibration,
  getPrinterCapabilities,
  getPrinters,
  getTemplates,
  previewTemplate,
  saveCalibration,
} from '../api/client';
import {
  buildPaperOptions,
  createFallbackPaper,
  findPaperById,
  paperLabel,
  paperSizeKey,
  printableAreaForPaper,
  rotatedPaperSize,
  toSupportedDpi,
} from '../api/printerPaper';
import type {
  LabelTemplate,
  PrinterCalibration,
  PrinterCapabilities,
  PrinterInfo,
  TemplatePreviewRequest,
} from '../api/types';

const { Paragraph, Text } = Typography;
const canvasMaxWidthPx = 640;
const defaultPaper = createFallbackPaper(50, 30);
const customPaperPrefix = 'custom_';

interface DebugComponent {
  id: string;
  xMm: number;
  yMm: number;
  widthMm: number;
  heightMm: number;
}

export function DebugPrint() {
  const [debugGrid, setDebugGrid] = useState(true);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loading, setLoading] = useState(false);
  const [loadingPrinters, setLoadingPrinters] = useState(false);
  const [loadingCapabilities, setLoadingCapabilities] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [savingCalibration, setSavingCalibration] = useState(false);
  const [printingCalibration, setPrintingCalibration] = useState(false);
  const [loadingTemplates, setLoadingTemplates] = useState(false);
  const [printers, setPrinters] = useState<PrinterInfo[]>([]);
  const [templates, setTemplates] = useState<LabelTemplate[]>([]);
  const [selectedTemplateId, setSelectedTemplateId] = useState('asset-50x30');
  const [capabilities, setCapabilities] = useState<PrinterCapabilities | null>(null);
  const [selectedPaperId, setSelectedPaperId] = useState(defaultPaper.id);
  const [customPaperSize, setCustomPaperSize] = useState({ widthMm: 50, heightMm: 30 });
  const [customPaperName, setCustomPaperName] = useState('自定义纸张');
  const [calibration, setCalibration] = useState<PrinterCalibration>(() =>
    createDefaultCalibration('Microsoft Print to PDF', defaultPaper.id, 203),
  );

  const customPaper = useMemo(
    () => ({
      ...createFallbackPaper(customPaperSize.widthMm, customPaperSize.heightMm),
      id: customPaperId(customPaperSize.widthMm, customPaperSize.heightMm),
      name: customPaperName.trim() || '自定义纸张',
      source: 'custom',
    }),
    [customPaperName, customPaperSize],
  );
  const paperOptions = useMemo(
    () => [...buildPaperOptions(capabilities, defaultPaper), customPaper],
    [capabilities, customPaper],
  );
  const selectedPaper = useMemo(
    () => (isCustomPaperId(selectedPaperId) ? customPaper : findPaperById(paperOptions, selectedPaperId) ?? paperOptions[0] ?? defaultPaper),
    [customPaper, paperOptions, selectedPaperId],
  );
  const driverPaperCount = capabilities?.papers.length ?? 0;
  const isCustomPaper = isCustomPaperId(selectedPaperId);
  const printableArea = useMemo(
    () => printableAreaForPaper(capabilities, selectedPaper),
    [capabilities, selectedPaper],
  );
  const canvasMetrics = useMemo(() => {
    const maxHeightPx = 360;
    const widthScale = canvasMaxWidthPx / selectedPaper.widthMm;
    const heightScale = maxHeightPx / selectedPaper.heightMm;
    const mmToPx = Math.min(widthScale, heightScale);
    return {
      widthPx: selectedPaper.widthMm * mmToPx,
      heightPx: selectedPaper.heightMm * mmToPx,
      mmToPx,
    };
  }, [selectedPaper]);
  const selectedTemplate = templates.find((template) => template.id === selectedTemplateId);
  const rotatedTemplateSize = useMemo(
    () =>
      rotatedPaperSize(
        selectedTemplate?.size.widthMm ?? defaultPaper.widthMm,
        selectedTemplate?.size.heightMm ?? defaultPaper.heightMm,
        calibration.rotation,
      ),
    [
      calibration.rotation,
      selectedTemplate?.size.heightMm,
      selectedTemplate?.size.widthMm,
    ],
  );
  const scaledLabelSize = useMemo(
    () => ({
      widthMm: rotatedTemplateSize.widthMm * calibration.scaleX,
      heightMm: rotatedTemplateSize.heightMm * calibration.scaleY,
    }),
    [calibration.scaleX, calibration.scaleY, rotatedTemplateSize.heightMm, rotatedTemplateSize.widthMm],
  );
  const scaledLabelExceedsPaper =
    scaledLabelSize.widthMm - selectedPaper.widthMm > 0.2 ||
    scaledLabelSize.heightMm - selectedPaper.heightMm > 0.2;
  const debugComponents = useMemo(
    () => {
      if (!selectedTemplate) {
        return [];
      }
      return selectedTemplate.components
        .map((component) => normalizeDebugComponent(component))
        .filter((component): component is DebugComponent => Boolean(component))
        .map((component) =>
          transformDebugComponent(
            component,
            selectedTemplate.size.widthMm,
            selectedTemplate.size.heightMm,
            calibration,
          ),
        );
    },
    [calibration, selectedTemplate],
  );

  useEffect(() => {
    void loadPrinters();
    void loadTemplates();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 首次挂载只加载一次打印机列表，后续由打印机选择变更触发能力刷新。
  }, []);

  useEffect(() => {
    if (!calibration.printerName) {
      return;
    }
    void loadCapabilities(calibration.printerName);
  }, [calibration.printerName]);

  useEffect(() => {
    if (!paperOptions.some((paper) => paper.id === selectedPaperId)) {
      setSelectedPaperId(paperOptions[0]?.id ?? defaultPaper.id);
    }
  }, [paperOptions, selectedPaperId]);

  useEffect(() => {
    if (calibration.paperKey === selectedPaper.id) {
      return;
    }
    setCalibration((current) => ({
      ...current,
      paperKey: selectedPaper.id,
    }));
  }, [calibration.paperKey, selectedPaper.id]);

  useEffect(() => {
    if (!calibration.printerName || !calibration.paperKey || !calibration.dpi) {
      return;
    }
    void loadSavedCalibration(calibration.printerName, calibration.paperKey, calibration.dpi);
  }, [calibration.printerName, calibration.paperKey, calibration.dpi]);

  useEffect(() => {
    if (!isCustomPaper) {
      return;
    }
    setCustomPaperSize({
      widthMm: roundMm(rotatedTemplateSize.widthMm),
      heightMm: roundMm(rotatedTemplateSize.heightMm),
    });
    setSelectedPaperId(customPaperId(rotatedTemplateSize.widthMm, rotatedTemplateSize.heightMm));
  }, [isCustomPaper, rotatedTemplateSize.heightMm, rotatedTemplateSize.widthMm]);

  async function loadPrinters() {
    setLoadingPrinters(true);
    try {
      const response = await getPrinters();
      setPrinters(response.items);
      const defaultPrinter = response.items.find((printer) => printer.isDefault) ?? response.items[0];
      if (defaultPrinter) {
        updatePrinter(defaultPrinter.name);
      }
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取打印机失败');
    } finally {
      setLoadingPrinters(false);
    }
  }

  async function loadTemplates() {
    setLoadingTemplates(true);
    try {
      const response = await getTemplates();
      setTemplates(response.items);
      if (!response.items.some((template) => template.id === selectedTemplateId)) {
        setSelectedTemplateId(response.items[0]?.id ?? '');
      }
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取模板失败');
    } finally {
      setLoadingTemplates(false);
    }
  }

  async function loadCapabilities(printerName: string) {
    setLoadingCapabilities(true);
    try {
      const response = await getPrinterCapabilities(printerName);
      setCapabilities(response);
      setSelectedPaperId((current) =>
        isCustomPaperId(current) || response.papers.some((paper) => paper.id === current)
          ? current
          : response.papers[0]?.id ?? defaultPaper.id,
      );
      setCalibration((current) => ({
        ...current,
        dpi: toSupportedDpi(response.dpi.x, current.dpi),
      }));
    } catch (error) {
      setCapabilities(null);
      setSelectedPaperId(defaultPaper.id);
      Message.warning(error instanceof Error ? error.message : '读取打印机纸张能力失败，已使用默认 50x30');
    } finally {
      setLoadingCapabilities(false);
    }
  }

  async function loadSavedCalibration(printerName: string, paperKey: string, dpi: 203 | 300 | 600) {
    try {
      const response = await getCalibration(printerName, paperKey, dpi);
      setCalibration(response);
    } catch (error) {
      setCalibration((current) => ({
        ...createDefaultCalibration(printerName, paperKey, dpi),
        updatedAt: current.updatedAt,
      }));
      Message.warning(error instanceof Error ? error.message : '未读取到校准参数，已使用默认值');
    }
  }

  function buildPreviewRequest(): TemplatePreviewRequest {
    return {
      templateId: selectedTemplateId,
      data: {
        assetCode: 'FA-2026-0001',
        assetName: 'ThinkPad X1',
        department: 'IT 部门',
      },
      options: {
        debugGrid,
        rotation: calibration.rotation,
        mirrorX: calibration.mirrorX,
        mirrorY: calibration.mirrorY,
        scaleX: calibration.scaleX,
        scaleY: calibration.scaleY,
        offsetXmm: calibration.offsetXmm,
        offsetYmm: calibration.offsetYmm,
        paper: {
          widthMm: selectedPaper.widthMm,
          heightMm: selectedPaper.heightMm,
        },
      },
    };
  }

  async function handleSaveCalibration() {
    setSavingCalibration(true);
    try {
      const response = await saveCalibration({
        ...calibration,
        paperKey: selectedPaper.id,
        updatedAt: new Date().toISOString(),
      });
      setCalibration(response);
      Message.success('校准参数已保存');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '保存校准参数失败');
    } finally {
      setSavingCalibration(false);
    }
  }

  function updateCalibration(patch: Partial<PrinterCalibration>) {
    setCalibration((current) => ({
      ...current,
      ...patch,
    }));
  }

  function updatePrinter(printerName: string) {
    setCalibration((current) => ({
      ...current,
      printerName,
    }));
  }

  function updatePaper(paperId: string) {
    setSelectedPaperId(paperId);
    setCalibration((current) => ({
      ...current,
      paperKey: paperId,
    }));
  }

  function updateCustomPaperName(name: string) {
    setCustomPaperName(name);
  }

  function updateCustomPaperSize(patch: Partial<{ widthMm: number; heightMm: number }>) {
    setCustomPaperSize((current) => {
      const next = {
        widthMm: patch.widthMm ?? current.widthMm,
        heightMm: patch.heightMm ?? current.heightMm,
      };
      setSelectedPaperId(customPaperId(next.widthMm, next.heightMm));
      return next;
    });
  }

  function resetCalibration() {
    setCalibration(createDefaultCalibration(calibration.printerName, selectedPaper.id, calibration.dpi));
  }

  function useRecommendedCustomPaper() {
    const widthMm = roundMm(rotatedTemplateSize.widthMm);
    const heightMm = roundMm(rotatedTemplateSize.heightMm);
    setCustomPaperSize({ widthMm, heightMm });
    updatePaper(customPaperId(widthMm, heightMm));
  }

  async function loadPreview() {
    setLoading(true);
    try {
      const response = await previewTemplate(buildPreviewRequest());
      setPreviewUrl(response.dataUrl);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成预览失败');
    } finally {
      setLoading(false);
    }
  }

  async function exportFinalPng() {
    setExporting(true);
    try {
      const response = await exportRenderedPng(buildPreviewRequest());
      setPreviewUrl(response.dataUrl);
      downloadDataUrl(response.dataUrl, response.fileName);
      Message.success(`最终 PNG 已导出：${response.path}`);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '导出最终 PNG 失败');
    } finally {
      setExporting(false);
    }
  }

  function exportPreviewPng() {
    if (!previewUrl) {
      Message.warning('请先生成预览');
      return;
    }
    downloadDataUrl(previewUrl, 'asset-50x30-preview.png');
  }

  async function printCalibrationPage() {
    if (!calibration.printerName.trim()) {
      Message.warning('请先选择打印机');
      return;
    }
    if (!selectedTemplateId) {
      Message.warning('请先选择模板');
      return;
    }

    setPrintingCalibration(true);
    try {
      const job = await createPrintJob({
        printerName: calibration.printerName,
        templateId: selectedTemplateId,
        copies: 1,
        data: [
          {
            assetCode: `CAL-${paperSizeKey(selectedPaper.widthMm, selectedPaper.heightMm)}`,
            assetName: '校准测试',
            department: selectedPaper.name,
          },
        ],
        options: {
          debugGrid: true,
          dpi: calibration.dpi,
          paper: {
            widthMm: selectedPaper.widthMm,
            heightMm: selectedPaper.heightMm,
          },
          rotation: calibration.rotation,
          mirrorX: calibration.mirrorX,
          mirrorY: calibration.mirrorY,
          scaleX: calibration.scaleX,
          scaleY: calibration.scaleY,
          offsetXmm: calibration.offsetXmm,
          offsetYmm: calibration.offsetYmm,
        },
      });
      Message.success(`校准页已提交打印任务：${job.jobId}`);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '提交校准打印失败');
    } finally {
      setPrintingCalibration(false);
    }
  }

  return (
    <Space direction="vertical" className="page-stack">
      <Paragraph>调试页会先按模板自身尺寸渲染标签，再把标签图按校准参数贴放到当前打印机纸张画布上。</Paragraph>
      <Grid.Row gutter={[20, 20]} align="start">
        <Grid.Col xs={24} xl={10}>
          <Form layout="vertical" className="calibration-form">
            <Form.Item label="模板">
              <Select
                value={selectedTemplateId || undefined}
                placeholder="选择模板"
                loading={loadingTemplates}
                onChange={(value) => setSelectedTemplateId(String(value))}
              >
                {templates.map((template) => (
                  <Select.Option key={template.id} value={template.id}>
                    {template.name}（{template.size.widthMm} x {template.size.heightMm}mm）
                  </Select.Option>
                ))}
              </Select>
            </Form.Item>
            <Form.Item label="打印机">
              <Select
                value={calibration.printerName || undefined}
                placeholder="选择打印机"
                loading={loadingPrinters}
                onChange={(value) => updatePrinter(String(value))}
              >
                {printers.map((printer) => (
                  <Select.Option key={printer.name} value={printer.name}>
                    {printer.name}{printer.isDefault ? '（默认）' : ''}
                  </Select.Option>
                ))}
              </Select>
            </Form.Item>
            <Form.Item label="纸张">
              <Select
                value={selectedPaper.id}
                placeholder="选择纸张"
                loading={loadingCapabilities}
                onChange={(value) => updatePaper(String(value))}
              >
                {paperOptions.map((paper) => (
                  <Select.Option key={paper.id} value={paper.id}>
                    {paperLabel(paper)}
                  </Select.Option>
                ))}
              </Select>
            </Form.Item>
            <Space wrap style={{ marginBottom: 12 }}>
              <Tag color={driverPaperCount > 0 ? 'arcoblue' : 'gray'}>
                驱动纸张 {driverPaperCount} 个
              </Tag>
              <Tag color={capabilities?.supportsCustomPaper ? 'green' : 'orange'}>
                {capabilities?.supportsCustomPaper ? '驱动声明支持自定义纸张' : '可使用应用内自定义纸张'}
              </Tag>
              <Button
                size="mini"
                icon={<IconRefresh />}
                loading={loadingCapabilities}
                disabled={!calibration.printerName}
                onClick={() => void loadCapabilities(calibration.printerName)}
              >
                刷新纸张
              </Button>
              <Button size="mini" onClick={useRecommendedCustomPaper}>
                使用旋转后标签尺寸
              </Button>
            </Space>
            {isCustomPaper ? (
              <Grid.Row gutter={12}>
                <Grid.Col span={8}>
                  <Form.Item label="自定义名称">
                    <Input
                      value={customPaperName}
                      onChange={updateCustomPaperName}
                    />
                  </Form.Item>
                </Grid.Col>
                <Grid.Col span={8}>
                  <Form.Item label="自定义宽度 mm">
                    <InputNumber
                      value={customPaper.widthMm}
                      min={1}
                      precision={2}
                      onChange={(value) => updateCustomPaperSize({ widthMm: Number(value ?? 1) })}
                    />
                  </Form.Item>
                </Grid.Col>
                <Grid.Col span={8}>
                  <Form.Item label="自定义高度 mm">
                    <InputNumber
                      value={customPaper.heightMm}
                      min={1}
                      precision={2}
                      onChange={(value) => updateCustomPaperSize({ heightMm: Number(value ?? 1) })}
                    />
                  </Form.Item>
                </Grid.Col>
              </Grid.Row>
            ) : null}
            <Grid.Row gutter={12}>
              <Grid.Col xs={24} sm={8}>
                <Form.Item label="DPI">
                  <Select
                    value={calibration.dpi}
                    onChange={(value) => updateCalibration({ dpi: toSupportedDpi(value, calibration.dpi) })}
                  >
                    <Select.Option value={203}>203</Select.Option>
                    <Select.Option value={300}>300</Select.Option>
                    <Select.Option value={600}>600</Select.Option>
                  </Select>
                </Form.Item>
              </Grid.Col>
              <Grid.Col xs={24} sm={8}>
                <Form.Item label="X 偏移 mm">
                  <InputNumber
                    value={calibration.offsetXmm}
                    step={0.1}
                    precision={2}
                    onChange={(value) => updateCalibration({ offsetXmm: Number(value ?? 0) })}
                  />
                </Form.Item>
              </Grid.Col>
              <Grid.Col xs={24} sm={8}>
                <Form.Item label="Y 偏移 mm">
                  <InputNumber
                    value={calibration.offsetYmm}
                    step={0.1}
                    precision={2}
                    onChange={(value) => updateCalibration({ offsetYmm: Number(value ?? 0) })}
                  />
                </Form.Item>
              </Grid.Col>
            </Grid.Row>
            <Grid.Row gutter={12}>
              <Grid.Col xs={24} sm={8}>
                <Form.Item label="X 缩放">
                  <InputNumber
                    value={calibration.scaleX}
                    min={0.1}
                    step={0.001}
                    precision={3}
                    onChange={(value) => updateCalibration({ scaleX: Number(value ?? 1) })}
                  />
                </Form.Item>
              </Grid.Col>
              <Grid.Col xs={24} sm={8}>
                <Form.Item label="Y 缩放">
                  <InputNumber
                    value={calibration.scaleY}
                    min={0.1}
                    step={0.001}
                    precision={3}
                    onChange={(value) => updateCalibration({ scaleY: Number(value ?? 1) })}
                  />
                </Form.Item>
              </Grid.Col>
              <Grid.Col xs={24} sm={8}>
                <Form.Item label="旋转">
                  <Select
                    value={calibration.rotation}
                    onChange={(value) => updateCalibration({ rotation: Number(value) as 0 | 90 | 180 | 270 })}
                  >
                    <Select.Option value={0}>0°</Select.Option>
                    <Select.Option value={90}>90°</Select.Option>
                    <Select.Option value={180}>180°</Select.Option>
                    <Select.Option value={270}>270°</Select.Option>
                  </Select>
                </Form.Item>
              </Grid.Col>
            </Grid.Row>
            <Space>
              <Switch
                checked={calibration.mirrorX}
                onChange={(mirrorX) => updateCalibration({ mirrorX })}
                checkedText="水平镜像"
                uncheckedText="水平镜像"
              />
              <Switch
                checked={calibration.mirrorY}
                onChange={(mirrorY) => updateCalibration({ mirrorY })}
                checkedText="垂直镜像"
                uncheckedText="垂直镜像"
              />
            </Space>
          </Form>
        </Grid.Col>
        <Grid.Col xs={24} xl={14}>
          <div className="debug-canvas-panel">
            <div className="debug-summary-grid">
              <MetricTag label="模板尺寸" value={selectedTemplate ? `${selectedTemplate.size.widthMm} x ${selectedTemplate.size.heightMm}mm` : '-'} color="cyan" />
              <MetricTag label="旋转后标签" value={`${formatMm(rotatedTemplateSize.widthMm)} x ${formatMm(rotatedTemplateSize.heightMm)}mm`} color="orange" />
              <MetricTag
                label="缩放后占用"
                value={`${formatMm(scaledLabelSize.widthMm)} x ${formatMm(scaledLabelSize.heightMm)}mm`}
                color={scaledLabelExceedsPaper ? 'red' : 'green'}
              />
              <MetricTag label="最终纸张" value={paperLabel(selectedPaper)} color="blue" />
              <MetricTag label="驱动能力" value={capabilities ? `驱动纸张 ${driverPaperCount} 个` : '默认纸张'} color={capabilities ? 'arcoblue' : 'gray'} />
              <MetricTag label="辅助显示" value="1mm / 5mm / 可打印区域" color="purple" />
            </div>
            <div className="debug-canvas-scroll">
              <div
                className="debug-label-canvas"
                style={canvasStyle(canvasMetrics)}
              >
                <div
                  className="debug-printable-area"
                  style={mmRectStyle(printableArea, canvasMetrics.mmToPx)}
                  aria-label="可打印区域"
                />
                {debugComponents.map((component) => (
                  <div
                    key={component.id}
                    className="debug-component-box"
                    style={mmRectStyle(component, canvasMetrics.mmToPx)}
                  >
                    <span>{component.id}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </Grid.Col>
      </Grid.Row>
      <Space className="debug-actions" wrap>
        <Switch checked={debugGrid} onChange={setDebugGrid} checkedText="网格" uncheckedText="无网格" />
        <Button icon={<IconRefresh />} loading={loading} onClick={loadPreview}>
          生成预览
        </Button>
        <Button
          icon={<IconPrinter />}
          loading={printingCalibration}
          onClick={() => void printCalibrationPage()}
        >
          打印校准页
        </Button>
        <Button icon={<IconSave />} loading={savingCalibration} onClick={handleSaveCalibration}>
          保存校准
        </Button>
        <Button onClick={resetCalibration}>重置校准</Button>
        <Button icon={<IconSave />} onClick={exportPreviewPng}>
          导出预览 PNG
        </Button>
        <Button icon={<IconDownload />} loading={exporting} onClick={exportFinalPng}>
          导出最终 PNG
        </Button>
      </Space>
      {previewUrl ? (
        <div className="debug-preview-panel">
          <Space wrap>
            <Tag color="blue">预览纸张 {paperLabel(selectedPaper)}</Tag>
            <Tag color="arcoblue">模板 {selectedTemplate ? paperLabel(createFallbackPaper(selectedTemplate.size.widthMm, selectedTemplate.size.heightMm)) : '-'}</Tag>
          </Space>
          <img className="debug-preview-image" src={previewUrl} alt="最终纸张预览" />
        </div>
      ) : null}
    </Space>
  );
}

function MetricTag({
  label,
  value,
  color,
}: {
  label: string;
  value: string;
  color: Parameters<typeof Tag>[0]['color'];
}) {
  return (
    <div className="debug-metric">
      <Text type="secondary" className="debug-metric-label">{label}</Text>
      <Tag color={color} className="debug-metric-value">{value}</Tag>
    </div>
  );
}

function createDefaultCalibration(
  printerName: string,
  paperKey: string,
  dpi: 203 | 300 | 600,
): PrinterCalibration {
  return {
    printerName,
    paperKey,
    dpi,
    offsetXmm: 0,
    offsetYmm: 0,
    scaleX: 1,
    scaleY: 1,
    rotation: 0,
    mirrorX: false,
    mirrorY: false,
    updatedAt: new Date().toISOString(),
  };
}

function downloadDataUrl(dataUrl: string, fileName: string) {
  const link = document.createElement('a');
  link.href = dataUrl;
  link.download = fileName;
  link.click();
}

function canvasStyle(metrics: { widthPx: number; heightPx: number; mmToPx: number }) {
  return {
    width: metrics.widthPx,
    height: metrics.heightPx,
    '--debug-grid-1mm': `${metrics.mmToPx}px`,
    '--debug-grid-5mm': `${metrics.mmToPx * 5}px`,
  } as CSSProperties & {
    '--debug-grid-1mm': string;
    '--debug-grid-5mm': string;
  };
}

function mmRectStyle(
  rect: {
    xMm?: number;
    yMm?: number;
    leftMm?: number;
    topMm?: number;
    widthMm: number;
    heightMm: number;
  },
  mmToPx: number,
) {
  const leftMm = rect.xMm ?? rect.leftMm ?? 0;
  const topMm = rect.yMm ?? rect.topMm ?? 0;

  return {
    left: leftMm * mmToPx,
    top: topMm * mmToPx,
    width: rect.widthMm * mmToPx,
    height: rect.heightMm * mmToPx,
  };
}

function normalizeDebugComponent(component: Record<string, unknown>): DebugComponent | null {
  const id = typeof component.id === 'string' ? component.id : '';
  const xMm = numberValue(component.xMm);
  const yMm = numberValue(component.yMm);
  const widthMm = numberValue(component.widthMm);
  const heightMm = numberValue(component.heightMm);
  if (!id || widthMm <= 0 || heightMm <= 0) {
    return null;
  }
  return {
    id,
    xMm,
    yMm,
    widthMm,
    heightMm,
  };
}

function transformDebugComponent(
  component: DebugComponent,
  templateWidthMm: number,
  templateHeightMm: number,
  calibration: PrinterCalibration,
): DebugComponent {
  let rect = { ...component };

  if (calibration.mirrorX) {
    rect = {
      ...rect,
      xMm: templateWidthMm - rect.xMm - rect.widthMm,
    };
  }
  if (calibration.mirrorY) {
    rect = {
      ...rect,
      yMm: templateHeightMm - rect.yMm - rect.heightMm,
    };
  }

  rect = rotateDebugRect(rect, templateWidthMm, templateHeightMm, calibration.rotation);

  return {
    ...rect,
    xMm: rect.xMm * calibration.scaleX + calibration.offsetXmm,
    yMm: rect.yMm * calibration.scaleY + calibration.offsetYmm,
    widthMm: rect.widthMm * calibration.scaleX,
    heightMm: rect.heightMm * calibration.scaleY,
  };
}

function rotateDebugRect(
  rect: DebugComponent,
  templateWidthMm: number,
  templateHeightMm: number,
  rotation: PrinterCalibration['rotation'],
): DebugComponent {
  switch (rotation) {
    case 90:
      return {
        ...rect,
        xMm: templateHeightMm - rect.yMm - rect.heightMm,
        yMm: rect.xMm,
        widthMm: rect.heightMm,
        heightMm: rect.widthMm,
      };
    case 180:
      return {
        ...rect,
        xMm: templateWidthMm - rect.xMm - rect.widthMm,
        yMm: templateHeightMm - rect.yMm - rect.heightMm,
      };
    case 270:
      return {
        ...rect,
        xMm: rect.yMm,
        yMm: templateWidthMm - rect.xMm - rect.widthMm,
        widthMm: rect.heightMm,
        heightMm: rect.widthMm,
      };
    default:
      return rect;
  }
}

function numberValue(value: unknown) {
  return typeof value === 'number' && Number.isFinite(value) ? value : 0;
}

function customPaperId(widthMm: number, heightMm: number) {
  return `${customPaperPrefix}${paperSizeKey(roundMm(widthMm), roundMm(heightMm))}`;
}

function isCustomPaperId(paperId: string) {
  return paperId.startsWith(customPaperPrefix);
}

function roundMm(value: number) {
  return Math.round(value * 100) / 100;
}

function formatMm(value: number) {
  return Number.isInteger(value) ? String(value) : value.toFixed(2).replace(/\.?0+$/, '');
}
