import {
  Button,
  Form,
  Grid,
  Input,
  InputNumber,
  Message,
  Modal,
  Select,
  Space,
  Switch,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconDownload, IconPrinter, IconRefresh, IconSave } from '@arco-design/web-react/icon';
import type { CSSProperties } from 'react';
import { useEffect, useMemo, useRef, useState } from 'react';
import {
  clearPrinterQueue,
  createPrintJob,
  exportRenderedPng,
  getCalibration,
  getPrinterCapabilities,
  getPrinters,
  getTemplates,
  printGdiSelfTest,
  previewTemplate,
  saveCalibration,
  saveTemplate,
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
  PrinterPaper,
  PrintPlacement,
  PrintSubmitMode,
  TemplatePreviewRequest,
} from '../api/types';

const { Paragraph, Text } = Typography;
const canvasMaxWidthPx = 640;
const defaultPaper = createFallbackPaper(50, 30);
const customPaperPrefix = 'custom_';
const previewDebounceMs = 450;

export function DebugPrint() {
  const [debugGrid, setDebugGrid] = useState(true);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loading, setLoading] = useState(false);
  const [loadingPrinters, setLoadingPrinters] = useState(false);
  const [loadingCapabilities, setLoadingCapabilities] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [savingCalibration, setSavingCalibration] = useState(false);
  const [printingCalibration, setPrintingCalibration] = useState(false);
  const [printingSelfTest, setPrintingSelfTest] = useState(false);
  const [clearingQueue, setClearingQueue] = useState(false);
  const [submitMode, setSubmitMode] = useState<PrintSubmitMode>('monochromeOnly');
  const [loadingTemplates, setLoadingTemplates] = useState(false);
  const [printers, setPrinters] = useState<PrinterInfo[]>([]);
  const [templates, setTemplates] = useState<LabelTemplate[]>([]);
  const [selectedTemplateId, setSelectedTemplateId] = useState('asset-50x30');
  const [capabilities, setCapabilities] = useState<PrinterCapabilities | null>(null);
  const [selectedPaperId, setSelectedPaperId] = useState(defaultPaper.id);
  const [customPaperSize, setCustomPaperSize] = useState({ widthMm: 50, heightMm: 30 });
  const [customPaperName, setCustomPaperName] = useState('自定义纸张');
  const [calibration, setCalibration] = useState<PrinterCalibration>(() =>
    createDefaultCalibration('', defaultPaper.id, 203),
  );
  const calibrationLoadKeyRef = useRef('');
  const capabilitiesLoadingRef = useRef(false);
  const previewRequestKeyRef = useRef('');
  const appliedTemplateDefaultsRef = useRef('');

  const customPaper = useMemo<PrinterPaper>(
    () => ({
      ...createFallbackPaper(customPaperSize.widthMm, customPaperSize.heightMm),
      id: customPaperId(customPaperSize.widthMm, customPaperSize.heightMm),
      name: customPaperName.trim() || '自定义纸张',
      source: 'custom',
    }),
    [customPaperName, customPaperSize],
  );
  const selectedTemplate = templates.find((template) => template.id === selectedTemplateId);
  const selectedPrinter = printers.find((printer) => printer.name === calibration.printerName);
  const templatePaper = useMemo<PrinterPaper | null>(() => {
    const settings = selectedTemplate?.printSettings;
    if (!settings?.paperWidthMm || !settings.paperHeightMm) {
      return null;
    }
    return {
      id: settings.paperId || customPaperId(settings.paperWidthMm, settings.paperHeightMm),
      name: settings.paperName || `${formatMm(settings.paperWidthMm)}mm x ${formatMm(settings.paperHeightMm)}mm`,
      widthMm: settings.paperWidthMm,
      heightMm: settings.paperHeightMm,
      source: 'template',
    };
  }, [selectedTemplate?.printSettings]);
  const paperOptions = useMemo(
    () => uniquePaperOptions([...buildPaperOptions(capabilities, defaultPaper), ...(templatePaper ? [templatePaper] : []), customPaper]),
    [capabilities, customPaper, templatePaper],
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
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 这里只跟随打印机名刷新驱动能力，避免模板套用纸张时被函数身份变化重复触发。
  }, [calibration.printerName]);

  useEffect(() => {
    if (paperOptions.some((paper) => paper.id === selectedPaperId)) {
      return;
    }
    const nextPaperId = paperOptions[0]?.id ?? defaultPaper.id;
    setSelectedPaperId((current) => (current === nextPaperId ? current : nextPaperId));
  }, [paperOptions, selectedPaperId]);

  useEffect(() => {
    if (calibration.paperKey === selectedPaper.id) {
      return;
    }
    setCalibration((current) => (
      current.paperKey === selectedPaper.id
        ? current
        : {
            ...current,
            paperKey: selectedPaper.id,
          }
    ));
  }, [calibration.paperKey, selectedPaper.id]);

  useEffect(() => {
    if (!calibration.printerName || !calibration.paperKey || !calibration.dpi || capabilitiesLoadingRef.current) {
      return;
    }
    void loadSavedCalibration(calibration.printerName, calibration.paperKey, calibration.dpi);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 这里按当前校准键加载保存参数，函数本身读取最新模板默认值，不作为触发源。
  }, [calibration.printerName, calibration.paperKey, calibration.dpi, loadingCapabilities]);

  useEffect(() => {
    if (!selectedTemplate) {
      return;
    }
    if (appliedTemplateDefaultsRef.current === selectedTemplate.id) {
      return;
    }
    appliedTemplateDefaultsRef.current = selectedTemplate.id;
    applyTemplatePrintSettings(selectedTemplate);
  }, [selectedTemplate]);

  useEffect(() => {
    if (!isCustomPaper) {
      return;
    }
    const widthMm = roundMm(rotatedTemplateSize.widthMm);
    const heightMm = roundMm(rotatedTemplateSize.heightMm);
    setCustomPaperSize((current) => (
      current.widthMm === widthMm && current.heightMm === heightMm
        ? current
        : { widthMm, heightMm }
    ));
    setSelectedPaperId((current) => {
      const nextPaperId = customPaperId(widthMm, heightMm);
      return current === nextPaperId ? current : nextPaperId;
    });
  }, [isCustomPaper, rotatedTemplateSize.heightMm, rotatedTemplateSize.widthMm]);

  useEffect(() => {
    if (!selectedTemplateId || !calibration.printerName || loadingTemplates || loadingCapabilities) {
      return undefined;
    }

    const timer = window.setTimeout(() => {
      void loadPreview(true);
    }, previewDebounceMs);

    return () => window.clearTimeout(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 预览请求依赖已逐项列出，避免 loadPreview 函数身份变化导致循环自动刷新。
  }, [
    calibration.dpi,
    calibration.mirrorX,
    calibration.mirrorY,
    calibration.offsetXmm,
    calibration.offsetYmm,
    calibration.placement,
    calibration.printerName,
    calibration.rotation,
    calibration.scaleX,
    calibration.scaleY,
    debugGrid,
    loadingCapabilities,
    loadingTemplates,
    selectedPaper.heightMm,
    selectedPaper.id,
    selectedPaper.widthMm,
    selectedTemplateId,
  ]);

  async function loadPrinters() {
    setLoadingPrinters(true);
    try {
      const response = await getPrinters();
      setPrinters(response.items);
      const defaultPrinter = response.items.find((printer) => printer.isDefault) ?? response.items[0];
      if (defaultPrinter) {
        setCalibration((current) => (
          current.printerName === defaultPrinter.name
            ? current
            : {
                ...current,
                printerName: defaultPrinter.name,
              }
        ));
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
        const nextTemplateId = response.items[0]?.id ?? '';
        setSelectedTemplateId((current) => (current === nextTemplateId ? current : nextTemplateId));
      }
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取模板失败');
    } finally {
      setLoadingTemplates(false);
    }
  }

  async function loadCapabilities(printerName: string) {
    capabilitiesLoadingRef.current = true;
    setLoadingCapabilities(true);
    try {
      const response = await getPrinterCapabilities(printerName);
      setCapabilities(response);
      const templatePaperId = selectedTemplate?.printSettings?.paperId;
      setSelectedPaperId((current) =>
        isCustomPaperId(current) ||
        response.papers.some((paper) => paper.id === current) ||
        (templatePaperId && current === templatePaperId)
          ? current
          : response.papers[0]?.id ?? defaultPaper.id,
      );
      setCalibration((current) => {
        const nextDpi = toSupportedDpi(response.dpi.x, current.dpi);
        return current.dpi === nextDpi ? current : { ...current, dpi: nextDpi };
      });
    } catch (error) {
      setCapabilities(null);
      setSelectedPaperId((current) => (current === defaultPaper.id ? current : defaultPaper.id));
      Message.warning(error instanceof Error ? error.message : '读取打印机纸张能力失败，已使用默认 50x30');
    } finally {
      capabilitiesLoadingRef.current = false;
      setLoadingCapabilities(false);
    }
  }

  async function loadSavedCalibration(printerName: string, paperKey: string, dpi: 203 | 300 | 600) {
    const requestKey = `${printerName}\n${paperKey}\n${dpi}`;
    calibrationLoadKeyRef.current = requestKey;
    try {
      const response = await getCalibration(printerName, paperKey, dpi);
      if (calibrationLoadKeyRef.current === requestKey) {
        setCalibration((current) => {
          const next = {
            ...response,
            ...templateCalibrationDefaults(selectedTemplate),
          };
          return calibrationEquals(current, next) ? current : next;
        });
      }
    } catch {
      if (calibrationLoadKeyRef.current !== requestKey) {
        return;
      }
      setCalibration((current) => {
        const next = {
          ...createDefaultCalibration(printerName, paperKey, dpi),
          ...templateCalibrationDefaults(selectedTemplate),
          updatedAt: current.updatedAt,
        };
        return calibrationEquals(current, next) ? current : next;
      });
    }
  }

  function buildPreviewRequest(): TemplatePreviewRequest {
    return {
      templateId: selectedTemplateId,
      template: selectedTemplate,
      data: resolveCalibrationData(selectedTemplate, selectedPaper),
      options: {
        debugGrid,
        rotation: calibration.rotation,
        mirrorX: calibration.mirrorX,
        mirrorY: calibration.mirrorY,
        scaleX: calibration.scaleX,
        scaleY: calibration.scaleY,
        placement: calibration.placement,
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
      if (selectedTemplate) {
        const updatedAt = new Date().toISOString();
        const nextPrintSettings = {
          ...(selectedTemplate.printSettings ?? {}),
          printerName: calibration.printerName,
          paperId: selectedPaper.id,
          paperName: selectedPaper.name,
          paperWidthMm: selectedPaper.widthMm,
          paperHeightMm: selectedPaper.heightMm,
          dpi: calibration.dpi,
          scaleX: calibration.scaleX,
          scaleY: calibration.scaleY,
          placement: calibration.placement,
          offsetXmm: calibration.offsetXmm,
          offsetYmm: calibration.offsetYmm,
        };
        await saveTemplate({
          ...selectedTemplate,
          printSettings: nextPrintSettings,
          updatedAt,
        });
        setTemplates((current) =>
          current.map((template) =>
            template.id === selectedTemplate.id
              ? {
                  ...template,
                  printSettings: nextPrintSettings,
                  updatedAt,
                }
              : template,
          ),
        );
        Message.success('校准参数已保存，并同步写入模板默认打印设置');
      } else {
        Message.success('校准参数已保存');
      }
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '保存校准参数失败');
    } finally {
      setSavingCalibration(false);
    }
  }

  function updateCalibration(patch: Partial<PrinterCalibration>) {
    setCalibration((current) => {
      const next = {
        ...current,
        ...patch,
      };
      return calibrationEquals(current, next) ? current : next;
    });
  }

  function updatePrinter(printerName: string) {
    setCalibration((current) => (
      current.printerName === printerName
        ? current
        : {
            ...current,
            printerName,
          }
    ));
  }

  function applyTemplatePrintSettings(template: LabelTemplate) {
    const settings = template.printSettings;
    const templateRotation = template.layout.rotation ?? 0;
    const templateMirrorX = template.layout.mirrorX ?? false;
    const templateMirrorY = template.layout.mirrorY ?? false;
    const paperSize = settings?.paperWidthMm && settings.paperHeightMm
      ? {
          widthMm: roundMm(settings.paperWidthMm),
          heightMm: roundMm(settings.paperHeightMm),
        }
      : rotatedPaperSize(template.size.widthMm, template.size.heightMm, templateRotation);
    const paperId = settings?.paperId || customPaperId(paperSize.widthMm, paperSize.heightMm);
    const paperName = settings?.paperName || '模板尺寸纸张';

    setCustomPaperName(paperName);
    setCustomPaperSize(paperSize);
    setSelectedPaperId((current) => (current === paperId ? current : paperId));
    setCalibration((current) => {
      const nextDpi = toSupportedDpi(settings?.dpi ?? current.dpi, current.dpi);
      const next = {
        ...current,
        printerName: settings?.printerName?.trim() || current.printerName,
        paperKey: paperId,
        dpi: nextDpi,
        offsetXmm: settings?.offsetXmm ?? 0,
        offsetYmm: settings?.offsetYmm ?? 0,
        scaleX: settings?.scaleX ?? 1,
        scaleY: settings?.scaleY ?? 1,
        placement: settings?.placement ?? 'topLeft',
        rotation: templateRotation,
        mirrorX: templateMirrorX,
        mirrorY: templateMirrorY,
      };
      return calibrationEquals(current, next) ? current : next;
    });
  }

  function updatePaper(paperId: string) {
    setSelectedPaperId((current) => (current === paperId ? current : paperId));
    setCalibration((current) => (
      current.paperKey === paperId
        ? current
        : {
            ...current,
            paperKey: paperId,
          }
    ));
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
      setSelectedPaperId((paperId) => {
        const nextPaperId = customPaperId(next.widthMm, next.heightMm);
        return paperId === nextPaperId ? paperId : nextPaperId;
      });
      if (current.widthMm === next.widthMm && current.heightMm === next.heightMm) {
        return current;
      }
      return next;
    });
  }

  function resetCalibration() {
    setCalibration({
      ...createDefaultCalibration(calibration.printerName, selectedPaper.id, calibration.dpi),
      ...templateCalibrationDefaults(selectedTemplate),
    });
  }

  function useRecommendedCustomPaper() {
    const widthMm = roundMm(rotatedTemplateSize.widthMm);
    const heightMm = roundMm(rotatedTemplateSize.heightMm);
    setCustomPaperSize({ widthMm, heightMm });
    updatePaper(customPaperId(widthMm, heightMm));
  }

  async function loadPreview(silent = false) {
    const request = buildPreviewRequest();
    const requestKey = JSON.stringify(request);
    previewRequestKeyRef.current = requestKey;
    setLoading(true);
    try {
      const response = await previewTemplate(request);
      if (previewRequestKeyRef.current === requestKey) {
        setPreviewUrl(response.dataUrl);
      }
    } catch (error) {
      if (!silent) {
        Message.error(error instanceof Error ? error.message : '生成预览失败');
      }
    } finally {
      if (previewRequestKeyRef.current === requestKey) {
        setLoading(false);
      }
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
    const printerError = printerBlockedMessage(selectedPrinter);
    if (printerError) {
      Message.error(printerError);
      return;
    }

    setPrintingCalibration(true);
    try {
      const job = await createPrintJob({
        printerName: calibration.printerName,
        templateId: selectedTemplateId,
        copies: 1,
        data: [resolveCalibrationData(selectedTemplate, selectedPaper)],
        options: {
          debugGrid,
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
          placement: calibration.placement,
          offsetXmm: calibration.offsetXmm,
          offsetYmm: calibration.offsetYmm,
          submitMode,
        },
      });
      Message.success(`校准页已提交打印任务：${job.jobId}`);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '提交校准打印失败');
    } finally {
      setPrintingCalibration(false);
    }
  }

  async function printSelfTestPage() {
    if (!calibration.printerName.trim()) {
      Message.warning('请先选择打印机');
      return;
    }

    setPrintingSelfTest(true);
    try {
      await printGdiSelfTest({
        printerName: calibration.printerName,
        paper: {
          widthMm: selectedPaper.widthMm,
          heightMm: selectedPaper.heightMm,
        },
      });
      Message.success('GDI 自检页已提交');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '提交 GDI 自检页失败');
    } finally {
      setPrintingSelfTest(false);
    }
  }

  async function handleClearQueue() {
    if (!calibration.printerName.trim()) {
      Message.warning('请先选择打印机');
      return;
    }

    Modal.confirm({
      title: '清空 Windows 打印队列',
      content: `将删除打印机“${calibration.printerName}”队列中的所有等待作业。已经进入设备内部缓存的作业可能无法撤回。`,
      okText: '清空队列',
      cancelText: '取消',
      okButtonProps: { status: 'danger' },
      onOk: async () => {
        setClearingQueue(true);
        try {
          const response = await clearPrinterQueue(calibration.printerName);
          Message.success(`已请求删除 ${response.deleted} 个队列作业`);
          await loadPrinters();
        } catch (error) {
          Message.error(error instanceof Error ? error.message : '清空打印队列失败');
        } finally {
          setClearingQueue(false);
        }
      },
    });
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
                onChange={(value) => {
                  appliedTemplateDefaultsRef.current = '';
                  setSelectedTemplateId(String(value));
                }}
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
            {selectedPrinter ? (
              <Space wrap style={{ marginTop: -12, marginBottom: 12 }}>
                <Tag color={printerStatusColor(selectedPrinter.status)}>
                  状态：{printerStatusText(selectedPrinter.status)}
                </Tag>
                {printerBlockedMessage(selectedPrinter) ? (
                  <Text type="warning">当前状态会阻止提交打印任务</Text>
                ) : null}
              </Space>
            ) : null}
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
            <Form.Item
              label="标签贴放位置"
              help="当标签小于纸张时先选择基准位置，再用 X/Y 偏移微调；同尺寸纸张下偏移会表现为边缘裁切。"
            >
              <Select
                value={calibration.placement}
                onChange={(value) => updateCalibration({ placement: value as PrintPlacement })}
              >
                <Select.Option value="topLeft">左上</Select.Option>
                <Select.Option value="topCenter">上中</Select.Option>
                <Select.Option value="topRight">右上</Select.Option>
                <Select.Option value="middleLeft">左中</Select.Option>
                <Select.Option value="center">居中</Select.Option>
                <Select.Option value="middleRight">右中</Select.Option>
                <Select.Option value="bottomLeft">左下</Select.Option>
                <Select.Option value="bottomCenter">下中</Select.Option>
                <Select.Option value="bottomRight">右下</Select.Option>
              </Select>
            </Form.Item>
            <Form.Item label="打印提交模式">
              <Select
                value={submitMode}
                onChange={(value) => setSubmitMode(value as PrintSubmitMode)}
              >
                <Select.Option value="monochromeOnly">仅黑白线段（稳定推荐）</Select.Option>
                <Select.Option value="bitmapOnly">仅位图（清晰但部分驱动易白纸）</Select.Option>
                <Select.Option value="compatibility">诊断混合模式（易触发驱动异常）</Select.Option>
                <Select.Option value="chromiumBitmap">Chromium 位图打印（实验）</Select.Option>
              </Select>
            </Form.Item>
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
              <MetricTag label="辅助显示" value="10mm 网格 / 可打印区域" color="purple" />
            </div>
            <div className="debug-canvas-scroll">
              {previewUrl ? (
                <div className="debug-preview-frame">
                  <img className="debug-canvas-image" src={previewUrl} alt="最终纸张画布" />
                  {loading ? <span className="debug-preview-loading">正在更新预览</span> : null}
                </div>
              ) : (
                <div
                  className="debug-label-canvas"
                  style={canvasStyle(canvasMetrics)}
                >
                  <div
                    className="debug-printable-area"
                    style={mmRectStyle(printableArea, canvasMetrics.mmToPx)}
                    aria-label="可打印区域"
                  />
                  <div className="debug-empty-hint">选择模板和打印机后会自动生成预览</div>
                </div>
              )}
            </div>
          </div>
        </Grid.Col>
      </Grid.Row>
      <Space className="debug-actions" wrap>
        <Switch checked={debugGrid} onChange={setDebugGrid} checkedText="网格" uncheckedText="无网格" />
        <Button icon={<IconRefresh />} loading={loading} onClick={() => void loadPreview(false)}>
          立即刷新预览
        </Button>
        <Button
          icon={<IconPrinter />}
          loading={printingCalibration}
          onClick={() => void printCalibrationPage()}
        >
          打印校准页
        </Button>
        <Button
          status="warning"
          loading={clearingQueue}
          disabled={!calibration.printerName}
          onClick={() => void handleClearQueue()}
        >
          清空队列
        </Button>
        <Button
          icon={<IconPrinter />}
          loading={printingSelfTest}
          onClick={() => void printSelfTestPage()}
        >
          GDI 自检页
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
  const colorMap: Record<PrinterInfo['status'], Parameters<typeof Tag>[0]['color']> = {
    ready: 'green',
    paused: 'orange',
    printing: 'arcoblue',
    offline: 'red',
    error: 'red',
    unknown: 'gray',
  };
  return colorMap[status];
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
    placement: 'topLeft',
    rotation: 0,
    mirrorX: false,
    mirrorY: false,
    updatedAt: new Date().toISOString(),
  };
}

function templateCalibrationDefaults(template: LabelTemplate | undefined): Partial<PrinterCalibration> {
  if (!template) {
    return {};
  }
  return {
    rotation: template.layout.rotation ?? 0,
    mirrorX: template.layout.mirrorX ?? false,
    mirrorY: template.layout.mirrorY ?? false,
    offsetXmm: template.printSettings?.offsetXmm ?? 0,
    offsetYmm: template.printSettings?.offsetYmm ?? 0,
    scaleX: template.printSettings?.scaleX ?? 1,
    scaleY: template.printSettings?.scaleY ?? 1,
    placement: template.printSettings?.placement ?? 'topLeft',
  };
}

function resolveCalibrationData(template: LabelTemplate | undefined, paper: PrinterPaper): Record<string, unknown> {
  const firstTemplateData = template?.testData?.find(isPlainRecord);
  return {
    assetCode: `CAL-${paperSizeKey(paper.widthMm, paper.heightMm)}`,
    assetName: '校准测试',
    department: paper.name,
    ...(firstTemplateData ?? {}),
  };
}

function calibrationEquals(left: PrinterCalibration, right: PrinterCalibration) {
  return (
    left.printerName === right.printerName &&
    left.paperKey === right.paperKey &&
    left.dpi === right.dpi &&
    left.offsetXmm === right.offsetXmm &&
    left.offsetYmm === right.offsetYmm &&
    left.scaleX === right.scaleX &&
    left.scaleY === right.scaleY &&
    left.placement === right.placement &&
    left.rotation === right.rotation &&
    left.mirrorX === right.mirrorX &&
    left.mirrorY === right.mirrorY &&
    left.updatedAt === right.updatedAt
  );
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
    '--debug-grid-10mm': `${metrics.mmToPx * 10}px`,
  } as CSSProperties & {
    '--debug-grid-10mm': string;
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

function customPaperId(widthMm: number, heightMm: number) {
  return `${customPaperPrefix}${paperSizeKey(roundMm(widthMm), roundMm(heightMm))}`;
}

function isCustomPaperId(paperId: string) {
  return paperId.startsWith(customPaperPrefix);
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

function roundMm(value: number) {
  return Math.round(value * 100) / 100;
}

function formatMm(value: number) {
  return Number.isInteger(value) ? String(value) : value.toFixed(2).replace(/\.?0+$/, '');
}

function isPlainRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}
