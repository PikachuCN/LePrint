import {
  Button,
  Card,
  Checkbox,
  Descriptions,
  Empty,
  Grid,
  Input,
  InputNumber,
  List,
  Message,
  Modal,
  Select,
  Space,
  Spin,
  Tabs,
  Tag,
  Typography,
} from '@arco-design/web-react';
import {
  IconArrowDown,
  IconArrowUp,
  IconCode,
  IconCopy,
  IconDelete,
  IconEdit,
  IconEye,
  IconLock,
  IconPlus,
  IconPrinter,
  IconRefresh,
  IconRobot,
  IconSave,
  IconUnlock,
} from '@arco-design/web-react/icon';
import type { CSSProperties } from 'react';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import {
  createPrintJob,
  generateTemplate,
  getPrinterCapabilities,
  getPrinters,
  getTemplates,
  previewTemplate,
  saveTemplate,
} from '../api/client';
import {
  buildPaperOptions,
  createFallbackPaper,
  findPaperById,
  findPaperBySize,
  paperLabel,
  paperSizeKey,
  rotatedPaperSize,
  toSupportedDpi,
} from '../api/printerPaper';
import type {
  LabelTemplate,
  PrintPlacement,
  PrinterCapabilities,
  PrinterInfo,
  PrinterPaper,
  TemplatePrintSettings,
} from '../api/types';

const { Paragraph, Text } = Typography;
const defaultCanvasWidthPx = 560;
const canvasPaddingPx = 24;
const canvasReservedHeightPx = 24;
const minComponentSizeMm = 2;
const defaultColor = '#000000';
const defaultBackground = '#ffffff';
const placementOptions: Array<{ value: PrintPlacement; label: string }> = [
  { value: 'topLeft', label: '左上' },
  { value: 'topCenter', label: '上中' },
  { value: 'topRight', label: '右上' },
  { value: 'middleLeft', label: '左中' },
  { value: 'center', label: '居中' },
  { value: 'middleRight', label: '右中' },
  { value: 'bottomLeft', label: '左下' },
  { value: 'bottomCenter', label: '下中' },
  { value: 'bottomRight', label: '右下' },
];
const fontFamilyOptions = [
  { value: 'Microsoft YaHei', label: '微软雅黑' },
  { value: 'SimSun', label: '宋体' },
  { value: 'SimHei', label: '黑体' },
  { value: 'KaiTi', label: '楷体' },
  { value: 'FangSong', label: '仿宋' },
  { value: 'Arial', label: 'Arial' },
  { value: 'Consolas', label: 'Consolas' },
];
const fallbackTestData = [
  {
    assetCode: 'FA-2026-0001',
    assetName: 'ThinkPad X1',
    department: 'IT 部门',
  },
];

type ComponentType = 'text' | 'qrcode' | 'barcode' | 'rect';
type ResizeHandle = 'east' | 'south' | 'southEast';
type GeometryField = 'xMm' | 'yMm' | 'widthMm' | 'heightMm';

interface EditorComponent {
  id: string;
  type: string;
  xMm: number;
  yMm: number;
  widthMm: number;
  heightMm: number;
  name?: string;
  rotate?: number;
  visible?: boolean;
  zIndex?: number;
  text?: string;
  binding?: string;
  value?: string;
  style?: Record<string, unknown>;
  locked: boolean;
  raw: Record<string, unknown>;
  index: number;
}

export function TemplateEditor() {
  const [templates, setTemplates] = useState<LabelTemplate[]>([]);
  const [activeTemplateId, setActiveTemplateId] = useState('');
  const [selectedComponentId, setSelectedComponentId] = useState('');
  const [clipboardComponent, setClipboardComponent] = useState<Record<string, unknown> | null>(null);
  const [dirty, setDirty] = useState(false);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loadingTemplates, setLoadingTemplates] = useState(false);
  const [loadingPreview, setLoadingPreview] = useState(false);
  const [previewModalVisible, setPreviewModalVisible] = useState(false);
  const [testDataModalVisible, setTestDataModalVisible] = useState(false);
  const [templateJsonModalVisible, setTemplateJsonModalVisible] = useState(false);
  const [savingLayout, setSavingLayout] = useState(false);
  const [printingTest, setPrintingTest] = useState(false);
  const [generating, setGenerating] = useState(false);
  const canvasRef = useRef<HTMLDivElement | null>(null);
  const [printers, setPrinters] = useState<PrinterInfo[]>([]);
  const [loadingPrinters, setLoadingPrinters] = useState(false);
  const [loadingCapabilities, setLoadingCapabilities] = useState(false);
  const [capabilities, setCapabilities] = useState<PrinterCapabilities | null>(null);
  const [canvasViewport, setCanvasViewport] = useState({
    width: defaultCanvasWidthPx,
    height: 640,
  });
  const [testData, setTestData] = useState(formatTestData(fallbackTestData));
  const [templateJsonDraft, setTemplateJsonDraft] = useState('');
  const [templateJsonError, setTemplateJsonError] = useState('');

  const activeTemplate = templates.find((template) => template.id === activeTemplateId);
  const canvasWrapRef = useRef<HTMLDivElement | null>(null);
  const defaultPrinterName = useMemo(
    () => printers.find((printer) => printer.isDefault)?.name ?? printers[0]?.name ?? '',
    [printers],
  );
  const templatePrinterName = activeTemplate?.printSettings?.printerName ?? defaultPrinterName;
  const fallbackPaper = useMemo(
    () => createFallbackPaper(activeTemplate?.size.widthMm ?? 50, activeTemplate?.size.heightMm ?? 30),
    [activeTemplate],
  );
  const recommendedPrintPaper = useMemo(() => {
    const size = rotatedPaperSize(
      activeTemplate?.size.widthMm ?? 50,
      activeTemplate?.size.heightMm ?? 30,
      activeTemplate?.layout.rotation ?? 0,
    );
    return createFallbackPaper(size.widthMm, size.heightMm);
  }, [activeTemplate]);
  const templateStoredPaper = useMemo(() => {
    const settings = activeTemplate?.printSettings;
    if (!settings?.paperWidthMm || !settings.paperHeightMm) {
      return null;
    }
    return {
      id: settings.paperId || paperSizeKey(settings.paperWidthMm, settings.paperHeightMm),
      name: settings.paperName || `${settings.paperWidthMm}mm x ${settings.paperHeightMm}mm`,
      widthMm: settings.paperWidthMm,
      heightMm: settings.paperHeightMm,
      source: 'template',
    } satisfies PrinterPaper;
  }, [activeTemplate?.printSettings]);
  const paperOptions = useMemo(
    () => uniquePapers([...buildPaperOptions(capabilities, recommendedPrintPaper), recommendedPrintPaper], templateStoredPaper),
    [capabilities, recommendedPrintPaper, templateStoredPaper],
  );
  const printPaper = useMemo(
    () => resolveTemplatePrintPaper(activeTemplate?.printSettings, paperOptions, recommendedPrintPaper),
    [activeTemplate?.printSettings, paperOptions, recommendedPrintPaper],
  );
  const templatePrintPlacement = activeTemplate?.printSettings?.placement ?? 'topLeft';
  const templatePrintScaleX = activeTemplate?.printSettings?.scaleX ?? 1;
  const templatePrintScaleY = activeTemplate?.printSettings?.scaleY ?? 1;
  const templatePrintOffsetXmm = activeTemplate?.printSettings?.offsetXmm ?? 0;
  const templatePrintOffsetYmm = activeTemplate?.printSettings?.offsetYmm ?? 0;
  const templatePrintDpi = toSupportedDpi(
    activeTemplate?.printSettings?.dpi ?? capabilities?.dpi.x ?? activeTemplate?.size.dpi,
    activeTemplate?.size.dpi ?? 203,
  );
  const components = useMemo(
    () => activeTemplate?.components.map((component, index) => normalizeComponent(component, index)) ?? [],
    [activeTemplate],
  );
  const selectedComponent = components.find((component) => component.id === selectedComponentId);
  const previewPaper = fallbackPaper;
  const isHtmlTemplate = activeTemplate?.mode === 'html';
  const editorPreviewData = useMemo(() => firstTestDataOrEmpty(testData), [testData]);
  const testDataStatus = useMemo(() => summarizeTestData(testData), [testData]);
  const canvasMetrics = useMemo(() => {
    if (!activeTemplate) {
      return null;
    }
    const availableWidth = Math.max(240, canvasViewport.width - canvasPaddingPx);
    const availableHeight = Math.max(260, canvasViewport.height - canvasPaddingPx - canvasReservedHeightPx);
    const maxWidthScale = availableWidth / activeTemplate.size.widthMm;
    const maxHeightScale = availableHeight / activeTemplate.size.heightMm;
    const defaultScale = defaultCanvasWidthPx / activeTemplate.size.widthMm;
    const mmToPx = Math.max(2, Math.min(defaultScale, maxWidthScale, maxHeightScale));
    return {
      widthPx: activeTemplate.size.widthMm * mmToPx,
      heightPx: activeTemplate.size.heightMm * mmToPx,
      mmToPx,
    };
  }, [activeTemplate, canvasViewport]);

  useEffect(() => {
    void loadTemplates();
    void loadPrinters();
  }, []);

  useEffect(() => {
    if (!templatePrinterName) {
      setCapabilities(null);
      return;
    }
    void loadCapabilities(templatePrinterName);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 这里只跟随模板默认打印机刷新驱动能力，避免编辑其他模板字段时反复读取纸张。
  }, [templatePrinterName]);

  useEffect(() => {
    if (!activeTemplate && templates[0]) {
      setActiveTemplateId(templates[0].id);
    }
  }, [activeTemplate, templates]);

  useEffect(() => {
    if (!components.some((component) => component.id === selectedComponentId)) {
      setSelectedComponentId(components[0]?.id ?? '');
    }
  }, [components, selectedComponentId]);

  useEffect(() => {
    if (!activeTemplate) {
      setTestData(formatTestData(fallbackTestData));
      return;
    }
    setTestData(formatTestData(resolveTemplateTestData(activeTemplate)));
    // eslint-disable-next-line react-hooks/exhaustive-deps -- 测试数据只在切换模板时重新载入，避免属性编辑时覆盖正在输入的 JSON 草稿。
  }, [activeTemplateId]);

  useLayoutEffect(() => {
    if (!canvasWrapRef.current) {
      return undefined;
    }
    const element = canvasWrapRef.current;
    const observer = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect;
      if (rect?.width && rect.height && Number.isFinite(rect.width) && Number.isFinite(rect.height)) {
        setCanvasViewport({ width: rect.width, height: rect.height });
      }
    });
    observer.observe(element);
    setCanvasViewport({ width: element.clientWidth, height: element.clientHeight });
    return () => observer.disconnect();
  }, []);

  async function loadTemplates() {
    setLoadingTemplates(true);
    try {
      const response = await getTemplates();
      setTemplates(response.items);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取模板失败');
    } finally {
      setLoadingTemplates(false);
    }
  }

  async function loadPrinters() {
    setLoadingPrinters(true);
    try {
      const response = await getPrinters();
      setPrinters(response.items);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取打印机失败');
    } finally {
      setLoadingPrinters(false);
    }
  }

  async function loadCapabilities(printerName: string) {
    setLoadingCapabilities(true);
    try {
      const response = await getPrinterCapabilities(printerName);
      setCapabilities(response);
      if (activeTemplate?.printSettings?.printerName === printerName && !activeTemplate.printSettings.dpi) {
        updateTemplatePrintSettings({
          dpi: toSupportedDpi(response.dpi.x, activeTemplate.size.dpi),
        });
      }
    } catch (error) {
      setCapabilities(null);
      Message.warning(error instanceof Error ? error.message : '读取打印机纸张能力失败，已使用模板尺寸纸张');
    } finally {
      setLoadingCapabilities(false);
    }
  }

  async function saveLayout() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }

    setSavingLayout(true);
    try {
      const template = buildTemplateDraftForSave(activeTemplate);
      if (!testDataStatus.ok) {
        Message.warning('测试数据格式有误，本次保存会保留上一次合法测试数据');
      }
      await saveTemplate(template);
      setDirty(false);
      Message.success('模板已保存');
      await loadTemplates();
      setActiveTemplateId(template.id);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '保存模板失败');
    } finally {
      setSavingLayout(false);
    }
  }

  async function generateAssetTemplate() {
    setGenerating(true);
    try {
      const response = await generateTemplate({
        scenario: '固定资产标签',
        labelSize: { widthMm: 50, heightMm: 30 },
        fields: [
          { name: 'assetCode', label: '资产编号', type: 'string' },
          { name: 'assetName', label: '资产名称', type: 'string' },
          { name: 'department', label: '部门', type: 'string' },
        ],
        requirements: '包含二维码，资产编号加粗，整体简洁',
      });
      await saveTemplate(response.template);
      Message.success(`已生成并保存模板：${response.template.name}`);
      await loadTemplates();
      setActiveTemplateId(response.template.id);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成模板失败');
    } finally {
      setGenerating(false);
    }
  }

  async function loadPreview() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }

    let data: Record<string, unknown>;
    try {
      data = parseTestDataItems(testData)[0];
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '测试数据必须是合法 JSON 对象或对象数组');
      return;
    }

    setLoadingPreview(true);
    try {
      const items = parseTestDataItems(testData);
      const draftTemplate = {
        ...activeTemplate,
        testData: items,
        updatedAt: new Date().toISOString(),
      };
      const response = await previewTemplate({
        templateId: draftTemplate.id,
        template: draftTemplate,
        data,
        options: {
          debugGrid: false,
          paper: {
            widthMm: printPaper.widthMm,
            heightMm: printPaper.heightMm,
          },
          rotation: activeTemplate.layout.rotation,
          mirrorX: activeTemplate.layout.mirrorX,
          mirrorY: activeTemplate.layout.mirrorY,
          scaleX: templatePrintScaleX,
          scaleY: templatePrintScaleY,
          placement: templatePrintPlacement,
          offsetXmm: templatePrintOffsetXmm,
          offsetYmm: templatePrintOffsetYmm,
        },
      });
      setPreviewUrl(response.dataUrl);
      setPreviewModalVisible(true);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成预览失败');
    } finally {
      setLoadingPreview(false);
    }
  }

  async function loadHtmlQuickPreview() {
    if (!activeTemplate || activeTemplate.mode !== 'html') {
      Message.warning('请先选择 HTML 模板');
      return;
    }

    let data: Record<string, unknown>;
    try {
      data = parseTestDataItems(testData)[0];
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '测试数据必须是合法 JSON 对象或对象数组');
      return;
    }

    setLoadingPreview(true);
    try {
      const items = parseTestDataItems(testData);
      const draftTemplate = {
        ...activeTemplate,
        testData: items,
        updatedAt: new Date().toISOString(),
      };
      const response = await previewTemplate({
        templateId: draftTemplate.id,
        template: draftTemplate,
        data,
        options: {
          debugGrid: false,
        },
      });
      setPreviewUrl(response.dataUrl);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成快速预览失败');
    } finally {
      setLoadingPreview(false);
    }
  }

  async function printTestLabel() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }
    if (!templatePrinterName.trim()) {
      Message.warning('请先选择打印机');
      return;
    }

    let items: Array<Record<string, unknown>>;
    try {
      items = parseTestDataItems(testData);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '测试数据必须是合法 JSON 对象或对象数组');
      return;
    }

    setPrintingTest(true);
    try {
      if (dirty) {
        await saveTemplate(buildTemplateDraftForSave(activeTemplate));
        setDirty(false);
      }
      const job = await createPrintJob({
        printerName: templatePrinterName,
        templateId: activeTemplate.id,
        copies: 1,
        data: items,
        options: {
          debugGrid: false,
          dpi: templatePrintDpi,
          paper: {
            widthMm: printPaper.widthMm,
            heightMm: printPaper.heightMm,
          },
          rotation: activeTemplate.layout.rotation,
          mirrorX: activeTemplate.layout.mirrorX,
          mirrorY: activeTemplate.layout.mirrorY,
          scaleX: templatePrintScaleX,
          scaleY: templatePrintScaleY,
          placement: templatePrintPlacement,
          offsetXmm: templatePrintOffsetXmm,
          offsetYmm: templatePrintOffsetYmm,
        },
      });
      Message.success(`测试打印任务已提交：${job.jobId}，共 ${job.totalItems} 条数据`);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '提交测试打印失败');
    } finally {
      setPrintingTest(false);
    }
  }

  function updateActiveTemplate(updater: (template: LabelTemplate) => LabelTemplate) {
    if (!activeTemplate) {
      return;
    }
    const nextTemplate = updater(activeTemplate);
    setTemplates((current) =>
      current.map((template) => (template.id === nextTemplate.id ? nextTemplate : template)),
    );
    setDirty(true);
  }

  function updateTemplatePrintSettings(patch: Partial<TemplatePrintSettings>) {
    updateActiveTemplate((template) => ({
      ...template,
      printSettings: cleanPrintSettings({
        ...(template.printSettings ?? {}),
        ...patch,
      }),
    }));
  }

  function updateTemplatePrinter(printerName: string) {
    updateTemplatePrintSettings({
      printerName,
      dpi: undefined,
    });
  }

  function updateTemplatePaper(paperId: string) {
    const paper = findPaperById(paperOptions, paperId) ?? recommendedPrintPaper;
    updateTemplatePrintSettings({
      paperId: paper.id,
      paperName: paper.name,
      paperWidthMm: roundMm(paper.widthMm),
      paperHeightMm: roundMm(paper.heightMm),
    });
  }

  function useRecommendedPrintPaper() {
    updateTemplatePaper(recommendedPrintPaper.id);
  }

  function updateTemplateField(path: string, value: unknown) {
    updateActiveTemplate((template) => setTemplateNestedValue(template, path, value));
  }

  function updateTestDataDraft(value: string) {
    setTestData(value);
    try {
      const items = parseTestDataItems(value);
      updateActiveTemplate((template) => ({
        ...template,
        testData: items,
      }));
    } catch {
      // 测试数据允许先输入半成品 JSON，只有合法对象数组才写回模板，避免保存不可用模板。
    }
  }

  function buildTemplateDraftForSave(template: LabelTemplate) {
    let testDataItems: Array<Record<string, unknown>> | null = null;
    try {
      testDataItems = parseTestDataItems(testData);
    } catch {
      testDataItems = null;
    }
    return {
      ...template,
      ...(testDataItems ? { testData: testDataItems } : {}),
      updatedAt: new Date().toISOString(),
    } as LabelTemplate;
  }

  function openTemplateJsonEditor() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }
    setTemplateJsonDraft(formatTemplateJson(buildTemplateDraftForSave(activeTemplate)));
    setTemplateJsonError('');
    setTemplateJsonModalVisible(true);
  }

  function updateTemplateJsonDraft(value: string) {
    setTemplateJsonDraft(value);
    if (templateJsonError) {
      setTemplateJsonError('');
    }
  }

  function formatTemplateJsonDraft() {
    try {
      const template = parseTemplateJsonDraft(templateJsonDraft);
      setTemplateJsonDraft(formatTemplateJson(template));
      setTemplateJsonError('');
    } catch (error) {
      setTemplateJsonError(error instanceof Error ? error.message : '标签 JSON 格式有误');
    }
  }

  function applyTemplateJsonDraft() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }

    try {
      const nextTemplate = {
        ...parseTemplateJsonDraft(templateJsonDraft),
        updatedAt: new Date().toISOString(),
      };
      const previousTemplateId = activeTemplate.id;
      setTemplates((current) =>
        current.map((template) => (template.id === previousTemplateId ? nextTemplate : template)),
      );
      setActiveTemplateId(nextTemplate.id);
      setSelectedComponentId(resolveSelectedComponentId(nextTemplate, selectedComponentId));
      setTestData(formatTestData(resolveTemplateTestData(nextTemplate)));
      setTemplateJsonDraft(formatTemplateJson(nextTemplate));
      setTemplateJsonError('');
      setTemplateJsonModalVisible(false);
      setDirty(true);
      Message.success('标签 JSON 已应用到画布');
    } catch (error) {
      setTemplateJsonError(error instanceof Error ? error.message : '标签 JSON 格式有误');
    }
  }

  function updateComponent(componentId: string, updater: (component: Record<string, unknown>) => Record<string, unknown>) {
    updateActiveTemplate((template) => ({
      ...template,
      components: template.components.map((component) =>
        String(component.id) === componentId ? updater(component) : component,
      ),
    }));
  }

  function addComponent(type: ComponentType) {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }
    if (activeTemplate.mode === 'html') {
      Message.warning('HTML 模板请直接编辑 HTML 内容');
      return;
    }
    const component = createComponent(type, activeTemplate);
    updateActiveTemplate((template) => ({
      ...template,
      components: [...template.components, component],
    }));
    setSelectedComponentId(String(component.id));
  }

  function copySelectedComponent() {
    if (!selectedComponent) {
      Message.warning('请先选择组件');
      return;
    }
    setClipboardComponent(cloneRecord(selectedComponent.raw));
    Message.success('组件已复制');
  }

  function pasteComponent() {
    if (!activeTemplate || !clipboardComponent) {
      Message.warning('请先复制组件');
      return;
    }
    const component = cloneRecord(clipboardComponent);
    const type = componentType(component.type);
    const id = nextComponentId(type);
    component.id = id;
    component.xMm = roundMm(clamp(numberValue(component.xMm) + 2, 0, activeTemplate.size.widthMm - numberValue(component.widthMm)));
    component.yMm = roundMm(clamp(numberValue(component.yMm) + 2, 0, activeTemplate.size.heightMm - numberValue(component.heightMm)));
    component.zIndex = activeTemplate.components.length;
    updateActiveTemplate((template) => ({
      ...template,
      components: [...template.components, component],
    }));
    setSelectedComponentId(id);
  }

  function deleteSelectedComponent() {
    if (!selectedComponent) {
      Message.warning('请先选择组件');
      return;
    }
    updateActiveTemplate((template) => ({
      ...template,
      components: template.components.filter((component) => String(component.id) !== selectedComponent.id),
    }));
    Message.success('组件已删除');
  }

  function moveLayer(direction: 'up' | 'down' | 'top' | 'bottom') {
    if (!selectedComponent) {
      Message.warning('请先选择组件');
      return;
    }
    updateActiveTemplate((template) => {
      const components = [...template.components];
      const index = components.findIndex((component) => String(component.id) === selectedComponent.id);
      if (index < 0) {
        return template;
      }
      const [component] = components.splice(index, 1);
      const targetIndex = layerTargetIndex(direction, index, components.length);
      components.splice(targetIndex, 0, component);
      return {
        ...template,
        components: components.map((item, itemIndex) => ({ ...item, zIndex: itemIndex })),
      };
    });
  }

  function toggleSelectedLock() {
    if (!selectedComponent) {
      Message.warning('请先选择组件');
      return;
    }
    updateComponent(selectedComponent.id, (component) => ({
      ...component,
      locked: !booleanValue(component.locked),
    }));
  }

  function moveComponent(componentId: string, nextXmm: number, nextYmm: number) {
    const component = components.find((item) => item.id === componentId);
    if (!component || component.locked) {
      return;
    }
    updateComponent(componentId, (rawComponent) => ({
      ...rawComponent,
      xMm: roundMm(nextXmm),
      yMm: roundMm(nextYmm),
    }));
  }

  function resizeComponent(componentId: string, nextWidthMm: number, nextHeightMm: number) {
    if (!activeTemplate) {
      return;
    }
    const component = components.find((item) => item.id === componentId);
    if (!component || component.locked) {
      return;
    }
    updateComponent(componentId, (rawComponent) => ({
      ...rawComponent,
      widthMm: roundMm(clamp(nextWidthMm, minComponentSizeMm, activeTemplate.size.widthMm - component.xMm)),
      heightMm: roundMm(clamp(nextHeightMm, minComponentSizeMm, activeTemplate.size.heightMm - component.yMm)),
    }));
  }

  function updateSelectedComponentGeometry(field: GeometryField, value: unknown) {
    if (!activeTemplate || !selectedComponent || selectedComponent.locked) {
      return;
    }
    const nextValue = Number(value);
    if (!Number.isFinite(nextValue)) {
      return;
    }

    if (field === 'xMm') {
      moveComponent(
        selectedComponent.id,
        clamp(nextValue, 0, activeTemplate.size.widthMm - selectedComponent.widthMm),
        selectedComponent.yMm,
      );
      return;
    }
    if (field === 'yMm') {
      moveComponent(
        selectedComponent.id,
        selectedComponent.xMm,
        clamp(nextValue, 0, activeTemplate.size.heightMm - selectedComponent.heightMm),
      );
      return;
    }
    if (field === 'widthMm') {
      resizeComponent(selectedComponent.id, nextValue, selectedComponent.heightMm);
      return;
    }
    resizeComponent(selectedComponent.id, selectedComponent.widthMm, nextValue);
  }

  function updateSelectedComponentField(path: string, value: unknown) {
    if (!selectedComponent) {
      return;
    }
    updateComponent(selectedComponent.id, (component) => setNestedValue(component, path, normalizeEmpty(value), component));
  }

  function startDrag(component: EditorComponent, event: React.PointerEvent<HTMLElement>) {
    if (!activeTemplate || !canvasMetrics || !canvasRef.current || component.locked) {
      return;
    }

    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    setSelectedComponentId(component.id);

    const canvasRect = canvasRef.current.getBoundingClientRect();
    const mmToPx = canvasMetrics.mmToPx;
    const templateWidthMm = activeTemplate.size.widthMm;
    const templateHeightMm = activeTemplate.size.heightMm;
    const pointerOffsetXmm = (event.clientX - canvasRect.left) / mmToPx - component.xMm;
    const pointerOffsetYmm = (event.clientY - canvasRect.top) / mmToPx - component.yMm;

    function handlePointerMove(moveEvent: PointerEvent) {
      const snapMm = moveEvent.shiftKey ? 5 : 1;
      const rawXmm = (moveEvent.clientX - canvasRect.left) / mmToPx - pointerOffsetXmm;
      const rawYmm = (moveEvent.clientY - canvasRect.top) / mmToPx - pointerOffsetYmm;
      const maxXmm = templateWidthMm - component.widthMm;
      const maxYmm = templateHeightMm - component.heightMm;

      moveComponent(
        component.id,
        snapToGrid(clamp(rawXmm, 0, maxXmm), snapMm),
        snapToGrid(clamp(rawYmm, 0, maxYmm), snapMm),
      );
    }

    function handlePointerUp() {
      window.removeEventListener('pointermove', handlePointerMove);
      window.removeEventListener('pointerup', handlePointerUp);
    }

    window.addEventListener('pointermove', handlePointerMove);
    window.addEventListener('pointerup', handlePointerUp, { once: true });
  }

  function startResize(
    component: EditorComponent,
    handle: ResizeHandle,
    event: React.PointerEvent<HTMLElement>,
  ) {
    if (!activeTemplate || !canvasMetrics || component.locked) {
      return;
    }

    event.preventDefault();
    event.stopPropagation();
    event.currentTarget.setPointerCapture(event.pointerId);
    setSelectedComponentId(component.id);

    const mmToPx = canvasMetrics.mmToPx;
    const startClientX = event.clientX;
    const startClientY = event.clientY;
    const startWidthMm = component.widthMm;
    const startHeightMm = component.heightMm;
    const maxWidthMm = activeTemplate.size.widthMm - component.xMm;
    const maxHeightMm = activeTemplate.size.heightMm - component.yMm;

    function handlePointerMove(moveEvent: PointerEvent) {
      const snapMm = moveEvent.shiftKey ? 5 : 1;
      const deltaXmm = (moveEvent.clientX - startClientX) / mmToPx;
      const deltaYmm = (moveEvent.clientY - startClientY) / mmToPx;
      const nextWidthMm =
        handle === 'east' || handle === 'southEast'
          ? snapToGrid(clamp(startWidthMm + deltaXmm, minComponentSizeMm, maxWidthMm), snapMm)
          : startWidthMm;
      const nextHeightMm =
        handle === 'south' || handle === 'southEast'
          ? snapToGrid(clamp(startHeightMm + deltaYmm, minComponentSizeMm, maxHeightMm), snapMm)
          : startHeightMm;

      resizeComponent(component.id, nextWidthMm, nextHeightMm);
    }

    function handlePointerUp() {
      window.removeEventListener('pointermove', handlePointerMove);
      window.removeEventListener('pointerup', handlePointerUp);
    }

    window.addEventListener('pointermove', handlePointerMove);
    window.addEventListener('pointerup', handlePointerUp, { once: true });
  }

  return (
    <Grid.Row gutter={[16, 16]}>
      <Grid.Col xs={24} lg={6}>
        <Card title="组件面板" className="editor-panel">
          <Space direction="vertical" className="page-stack">
            <Select
              value={activeTemplateId || undefined}
              placeholder="选择模板"
              loading={loadingTemplates}
              onChange={(value) => setActiveTemplateId(String(value))}
            >
              {templates.map((template) => (
                <Select.Option key={template.id} value={template.id}>
                  {template.name}
                </Select.Option>
              ))}
            </Select>
            {activeTemplate ? (
              <FieldLabel label="模板名称">
                <Input
                  value={activeTemplate.name}
                  placeholder="请输入模板名称"
                  onChange={(value) => updateTemplateField('name', value)}
                />
              </FieldLabel>
            ) : null}
            <Space wrap>
              <Button icon={<IconPlus />} disabled={isHtmlTemplate} onClick={() => addComponent('text')}>
                文本
              </Button>
              <Button icon={<IconPlus />} disabled={isHtmlTemplate} onClick={() => addComponent('qrcode')}>
                二维码
              </Button>
              <Button icon={<IconPlus />} disabled={isHtmlTemplate} onClick={() => addComponent('barcode')}>
                条形码
              </Button>
              <Button icon={<IconPlus />} disabled={isHtmlTemplate} onClick={() => addComponent('rect')}>
                矩形
              </Button>
            </Space>
            <Button icon={<IconRobot />} loading={generating} onClick={generateAssetTemplate}>
              AI 生成固定资产模板
            </Button>
            {isHtmlTemplate ? (
              <Paragraph type="secondary">当前模板为 HTML 模式，左侧组件列表不参与渲染，请在中间编辑区编辑 HTML 和 CSS。</Paragraph>
            ) : (
              <>
                <Paragraph type="secondary">拖动画布组件默认按 1mm 吸附，按住 Shift 按 5mm 吸附。</Paragraph>
                <div className="editor-component-list-scroll">
                  <List
                    size="small"
                    bordered={false}
                    dataSource={components}
                    noDataElement={<Empty description="暂无组件" />}
                    render={(component) => (
                      <List.Item
                        key={component.id}
                        className={component.id === selectedComponentId ? 'editor-component-active' : ''}
                        onClick={() => setSelectedComponentId(component.id)}
                      >
                        <Space direction="vertical" size={2} className="page-stack">
                          <Space>
                            <Tag color={componentColor(component.type)}>
                              {component.index + 1}. {componentTypeName(component.type)}
                            </Tag>
                            {component.locked ? <Tag color="orangered">锁定</Tag> : null}
                          </Space>
                          <Text className="editor-list-title">{component.id}</Text>
                          <Text type="secondary" className="editor-list-summary">
                            {componentSummary(component)}
                          </Text>
                        </Space>
                      </List.Item>
                    )}
                  />
                </div>
              </>
            )}
          </Space>
        </Card>
      </Grid.Col>
      <Grid.Col xs={24} lg={12}>
        <Card title={isHtmlTemplate ? 'HTML 模板' : '标签画布'} className="editor-panel">
          <Space direction="vertical" size={12} className="page-stack">
            <Space direction="vertical" size={8} className="editor-card-actions">
              {!isHtmlTemplate ? (
                <Space wrap>
                <Button icon={<IconCopy />} disabled={!selectedComponent} onClick={copySelectedComponent}>
                  复制
                </Button>
                <Button icon={<IconCopy />} disabled={!clipboardComponent} onClick={pasteComponent}>
                  粘贴
                </Button>
                <Button icon={<IconDelete />} status="danger" disabled={!selectedComponent} onClick={deleteSelectedComponent}>
                  删除
                </Button>
                <Button icon={selectedComponent?.locked ? <IconUnlock /> : <IconLock />} disabled={!selectedComponent} onClick={toggleSelectedLock}>
                  {selectedComponent?.locked ? '解锁' : '锁定'}
                </Button>
                <Button icon={<IconArrowUp />} disabled={!selectedComponent} onClick={() => moveLayer('up')}>
                  上移
                </Button>
                <Button icon={<IconArrowDown />} disabled={!selectedComponent} onClick={() => moveLayer('down')}>
                  下移
                </Button>
                <Button disabled={!selectedComponent} onClick={() => moveLayer('top')}>
                  置顶
                </Button>
                <Button disabled={!selectedComponent} onClick={() => moveLayer('bottom')}>
                  置底
                </Button>
              </Space>
              ) : null}
              <Space wrap>
                <Button icon={<IconEye />} loading={loadingPreview} onClick={loadPreview}>
                  预览
                </Button>
                <Button icon={<IconCode />} onClick={openTemplateJsonEditor}>
                  编辑标签 JSON
                </Button>
                <Button icon={<IconEdit />} onClick={() => setTestDataModalVisible(true)}>
                  测试数据
                </Button>
                <Button icon={<IconPrinter />} loading={printingTest} onClick={printTestLabel}>
                  测试打印
                </Button>
                <Button icon={<IconSave />} loading={savingLayout} disabled={!dirty} onClick={saveLayout}>
                  保存
                </Button>
              </Space>
            </Space>
            <Space wrap>
              <Tag color="blue">标签尺寸 {paperLabel(previewPaper)}</Tag>
              <Tag color="green">预览纸张跟随标签尺寸</Tag>
              <Tag color="orange">测试打印纸张 {paperLabel(printPaper)}</Tag>
            </Space>
            <Spin loading={loadingTemplates}>
              {activeTemplate && isHtmlTemplate ? (
                <HtmlTemplateEditor
                  template={activeTemplate}
                  previewUrl={previewUrl}
                  loadingPreview={loadingPreview}
                  updateField={updateTemplateField}
                  onPreview={loadHtmlQuickPreview}
                />
              ) : activeTemplate && canvasMetrics ? (
                <div className="editor-canvas-wrap" ref={canvasWrapRef}>
                  <div
                    className="editor-label-canvas"
                    ref={canvasRef}
                    style={canvasStyle(canvasMetrics.widthPx, canvasMetrics.heightPx, canvasMetrics.mmToPx)}
                  >
                    {components.map((component) => (
                      <div
                        key={component.id}
                        className={[
                          'editor-component',
                          component.id === selectedComponentId ? 'editor-component-selected' : '',
                          component.locked ? 'editor-component-locked' : '',
                        ]
                          .filter(Boolean)
                          .join(' ')}
                        role="button"
                        tabIndex={0}
                        style={componentStyle(component, canvasMetrics.mmToPx)}
                        onClick={() => setSelectedComponentId(component.id)}
                        onPointerDown={(event) => startDrag(component, event)}
                      >
                        {renderCanvasComponent(component, editorPreviewData, canvasMetrics.mmToPx)}
                        {component.locked ? <span className="editor-lock-badge">锁</span> : null}
                        {component.id === selectedComponentId && !component.locked ? (
                          <>
                            <span
                              className="editor-resize-handle editor-resize-handle-east"
                              aria-label="向右调整宽度"
                              onPointerDown={(event) => startResize(component, 'east', event)}
                            />
                            <span
                              className="editor-resize-handle editor-resize-handle-south"
                              aria-label="向下调整高度"
                              onPointerDown={(event) => startResize(component, 'south', event)}
                            />
                            <span
                              className="editor-resize-handle editor-resize-handle-south-east"
                              aria-label="同时调整宽度和高度"
                              onPointerDown={(event) => startResize(component, 'southEast', event)}
                            />
                          </>
                        ) : null}
                      </div>
                    ))}
                  </div>
                </div>
              ) : (
                <Empty description="请选择模板" />
              )}
            </Spin>
          </Space>
        </Card>
      </Grid.Col>
      <Grid.Col xs={24} lg={6}>
        <Card title="属性面板" className="editor-panel">
          <Tabs defaultActiveTab="component">
            <Tabs.TabPane key="component" title="组件">
              {isHtmlTemplate ? (
                <Empty description="HTML 模板没有结构化组件，请在中间编辑区编辑 HTML 和 CSS" />
              ) : selectedComponent && activeTemplate ? (
                <Space direction="vertical" className="page-stack">
                  <Descriptions
                    size="small"
                    column={1}
                    data={[
                      { label: '类型', value: componentTypeName(selectedComponent.type) },
                      { label: '层级', value: selectedComponent.index + 1 },
                      { label: '状态', value: selectedComponent.locked ? '已锁定' : '可编辑' },
                    ]}
                  />
                  <CommonComponentFields
                    component={selectedComponent}
                    activeTemplate={activeTemplate}
                    updateGeometry={updateSelectedComponentGeometry}
                    updateField={updateSelectedComponentField}
                  />
                  <ComponentSpecificFields component={selectedComponent} updateField={updateSelectedComponentField} />
                </Space>
              ) : (
                <Empty description="请选择组件" />
              )}
            </Tabs.TabPane>
            <Tabs.TabPane key="template" title="模板">
              {activeTemplate ? (
                <TemplateFields
                  template={activeTemplate}
                  printers={printers}
                  printerName={templatePrinterName}
                  paperOptions={paperOptions}
                  printPaper={printPaper}
                  recommendedPaper={recommendedPrintPaper}
                  printDpi={templatePrintDpi}
                  printScaleX={templatePrintScaleX}
                  printScaleY={templatePrintScaleY}
                  printPlacement={templatePrintPlacement}
                  printOffsetXmm={templatePrintOffsetXmm}
                  printOffsetYmm={templatePrintOffsetYmm}
                  loadingPrinters={loadingPrinters}
                  loadingCapabilities={loadingCapabilities}
                  capabilities={capabilities}
                  updateField={updateTemplateField}
                  updatePrinter={updateTemplatePrinter}
                  updatePaper={updateTemplatePaper}
                  updatePrintSettings={updateTemplatePrintSettings}
                  refreshCapabilities={() => templatePrinterName && void loadCapabilities(templatePrinterName)}
                  useRecommendedPaper={useRecommendedPrintPaper}
                />
              ) : (
                <Empty description="请选择模板" />
              )}
            </Tabs.TabPane>
          </Tabs>
        </Card>
      </Grid.Col>
      <Modal
        title="预览 PNG"
        visible={previewModalVisible}
        footer={null}
        className="editor-preview-modal"
        onCancel={() => setPreviewModalVisible(false)}
      >
        <Space wrap style={{ marginBottom: 12 }}>
          <Tag color="blue">预览纸张 {paperLabel(printPaper)}</Tag>
          <Tag color="green">DPI {activeTemplate?.size.dpi ?? '-'}</Tag>
        </Space>
        {previewUrl ? (
          <div className="editor-preview-modal-body">
            <img className="editor-preview-image" src={previewUrl} alt="模板预览" />
          </div>
        ) : (
          <Empty description="请先生成预览" />
        )}
      </Modal>
      <Modal
        title="测试数据"
        visible={testDataModalVisible}
        footer={null}
        className="editor-test-data-modal"
        onCancel={() => setTestDataModalVisible(false)}
      >
        <Paragraph type="secondary">支持单个 JSON 对象或对象数组；预览使用第一条数据，测试打印会按数组批量提交。</Paragraph>
        <Paragraph type="secondary">合法 JSON 会随模板保存；格式有误时只保留在输入框中，不会写入模板。</Paragraph>
        <Space direction="vertical" className="page-stack" style={{ marginBottom: 12 }}>
          <Select
            value={templatePrinterName || undefined}
            placeholder="选择打印机"
            loading={loadingPrinters}
            onChange={(value) => updateTemplatePrinter(String(value))}
          >
            {printers.map((printer) => (
              <Select.Option key={printer.name} value={printer.name}>
                {printer.name}{printer.isDefault ? '（默认）' : ''}
              </Select.Option>
            ))}
          </Select>
          <Space wrap>
            <Tag color="blue">提交纸张：{paperLabel(printPaper)}</Tag>
            <Tag color="green">提交 DPI：{templatePrintDpi}</Tag>
            <Tag color={testDataStatus.ok ? 'green' : 'red'}>{testDataStatus.text}</Tag>
          </Space>
        </Space>
        <Input.TextArea
          value={testData}
          className="editor-test-data-textarea"
          autoSize={{ minRows: 14, maxRows: 24 }}
          onChange={updateTestDataDraft}
        />
      </Modal>
      <Modal
        title="编辑标签 JSON"
        visible={templateJsonModalVisible}
        className="editor-template-json-modal"
        okText="应用到画布"
        cancelText="取消"
        onOk={applyTemplateJsonDraft}
        onCancel={() => setTemplateJsonModalVisible(false)}
      >
        <Paragraph type="secondary">直接编辑当前标签模板 JSON，应用后会刷新画布；需要点击保存才会写入本地模板库。</Paragraph>
        <Space direction="vertical" className="page-stack">
          <Space wrap>
            <Button size="small" icon={<IconCode />} onClick={formatTemplateJsonDraft}>
              格式化 JSON
            </Button>
            <Tag color={templateJsonError ? 'red' : 'blue'}>
              {templateJsonError || '当前草稿未保存'}
            </Tag>
          </Space>
          <Input.TextArea
            value={templateJsonDraft}
            className="editor-json-textarea"
            autoSize={{ minRows: 18, maxRows: 30 }}
            onChange={updateTemplateJsonDraft}
          />
        </Space>
      </Modal>
    </Grid.Row>
  );
}

interface CommonComponentFieldsProps {
  component: EditorComponent;
  activeTemplate: LabelTemplate;
  updateGeometry: (field: GeometryField, value: unknown) => void;
  updateField: (path: string, value: unknown) => void;
}

function CommonComponentFields({
  component,
  activeTemplate,
  updateGeometry,
  updateField,
}: CommonComponentFieldsProps) {
  return (
    <>
      <FieldLabel label="组件 ID">
        <Input value={component.id} onChange={(value) => updateField('id', value)} />
      </FieldLabel>
      <FieldLabel label="名称">
        <Input value={component.name ?? ''} placeholder="可选" onChange={(value) => updateField('name', value)} />
      </FieldLabel>
      <Grid.Row gutter={[8, 8]}>
        <Grid.Col span={12}>
          <FieldLabel label="X mm">
            <InputNumber
              value={component.xMm}
              min={0}
              max={activeTemplate.size.widthMm - component.widthMm}
              precision={2}
              disabled={component.locked}
              onChange={(value) => updateGeometry('xMm', value)}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="Y mm">
            <InputNumber
              value={component.yMm}
              min={0}
              max={activeTemplate.size.heightMm - component.heightMm}
              precision={2}
              disabled={component.locked}
              onChange={(value) => updateGeometry('yMm', value)}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="宽度 mm">
            <InputNumber
              value={component.widthMm}
              min={minComponentSizeMm}
              max={activeTemplate.size.widthMm - component.xMm}
              precision={2}
              disabled={component.locked}
              onChange={(value) => updateGeometry('widthMm', value)}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="高度 mm">
            <InputNumber
              value={component.heightMm}
              min={minComponentSizeMm}
              max={activeTemplate.size.heightMm - component.yMm}
              precision={2}
              disabled={component.locked}
              onChange={(value) => updateGeometry('heightMm', value)}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="旋转">
            <InputNumber value={component.rotate ?? 0} min={0} max={360} onChange={(value) => updateField('rotate', value)} />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="zIndex">
            <InputNumber value={component.zIndex ?? component.index} onChange={(value) => updateField('zIndex', value)} />
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <Space wrap>
        <Checkbox checked={component.visible !== false} onChange={(checked) => updateField('visible', checked)}>
          可见
        </Checkbox>
        <Checkbox checked={component.locked} onChange={(checked) => updateField('locked', checked)}>
          锁定
        </Checkbox>
      </Space>
    </>
  );
}

interface ComponentSpecificFieldsProps {
  component: EditorComponent;
  updateField: (path: string, value: unknown) => void;
}

function ComponentSpecificFields({ component, updateField }: ComponentSpecificFieldsProps) {
  if (component.type === 'text') {
    return <TextFields component={component} updateField={updateField} />;
  }
  if (component.type === 'qrcode') {
    return <QrCodeFields component={component} updateField={updateField} />;
  }
  if (component.type === 'barcode') {
    return <BarcodeFields component={component} updateField={updateField} />;
  }
  if (component.type === 'rect') {
    return <RectFields component={component} updateField={updateField} />;
  }
  return <Empty description="暂不支持编辑该组件类型" />;
}

function TextFields({ component, updateField }: ComponentSpecificFieldsProps) {
  const style = component.style ?? {};
  const insertRichTextMarker = (marker: '++' | '~~' | '^' | '~') => {
    const text = textInput(component.text);
    updateField('text', `${text}${marker}文字${marker}`);
  };
  return (
    <>
      <FieldLabel label="固定文本">
        <Input.TextArea
          value={textInput(component.text)}
          autoSize={{ minRows: 2, maxRows: 4 }}
          placeholder="使用人:{{assetName}}"
          onChange={(value) => updateField('text', value)}
        />
      </FieldLabel>
      <Space wrap>
        <Button size="mini" onClick={() => insertRichTextMarker('++')}>下划线</Button>
        <Button size="mini" onClick={() => insertRichTextMarker('~~')}>删除线</Button>
        <Button size="mini" onClick={() => insertRichTextMarker('^')}>上标</Button>
        <Button size="mini" onClick={() => insertRichTextMarker('~')}>下标</Button>
      </Space>
      <FieldLabel label="绑定字段">
        <Input value={textInput(component.binding)} placeholder="assetCode" onChange={(value) => updateField('binding', value)} />
      </FieldLabel>
      <Paragraph type="secondary">固定文本支持变量和行内标记，例如：使用人:++{'{{assetName}}'}++。如果填写绑定字段，将优先使用绑定字段的纯文本值。</Paragraph>
      <FieldLabel label="字体">
        <Select value={stringOr(style.fontFamily, 'Microsoft YaHei')} onChange={(value) => updateField('style.fontFamily', value)}>
          {fontFamilyOptions.map((option) => (
            <Select.Option key={option.value} value={option.value}>
              {option.label}
            </Select.Option>
          ))}
        </Select>
      </FieldLabel>
      <Grid.Row gutter={[8, 8]}>
        <Grid.Col span={12}>
          <FieldLabel label="字号 pt">
            <InputNumber value={numberOr(style.fontSizePt, 9)} min={1} max={72} onChange={(value) => updateField('style.fontSizePt', value)} />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="最小字号">
            <InputNumber value={numberOr(style.minFontSizePt, 6)} min={1} max={72} onChange={(value) => updateField('style.minFontSizePt', value)} />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="最大字号">
            <InputNumber value={numberOr(style.maxFontSizePt, numberOr(style.fontSizePt, 9))} min={1} max={72} onChange={(value) => updateField('style.maxFontSizePt', value)} />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="行高">
            <InputNumber value={numberOr(style.lineHeight, 1.2)} min={0.5} max={3} precision={2} onChange={(value) => updateField('style.lineHeight', value)} />
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <Space wrap>
        <Checkbox checked={booleanValue(style.autoFit)} onChange={(checked) => updateField('style.autoFit', checked)}>
          自动缩放
        </Checkbox>
        <Checkbox checked={booleanValue(style.bold)} onChange={(checked) => updateField('style.bold', checked)}>
          粗体
        </Checkbox>
        <Checkbox checked={booleanValue(style.italic)} onChange={(checked) => updateField('style.italic', checked)}>
          斜体
        </Checkbox>
        <Checkbox checked={booleanValue(style.reverse)} onChange={(checked) => updateField('style.reverse', checked)}>
          反黑
        </Checkbox>
        <Checkbox checked={booleanValue(style.multiline)} onChange={(checked) => updateField('style.multiline', checked)}>
          多行
        </Checkbox>
      </Space>
      <Grid.Row gutter={[8, 8]}>
        <Grid.Col span={12}>
          <FieldLabel label="水平对齐">
            <Select value={stringOr(style.align, 'left')} onChange={(value) => updateField('style.align', value)}>
              <Select.Option value="left">左对齐</Select.Option>
              <Select.Option value="center">居中</Select.Option>
              <Select.Option value="right">右对齐</Select.Option>
            </Select>
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="垂直对齐">
            <Select value={stringOr(style.verticalAlign, 'top')} onChange={(value) => updateField('style.verticalAlign', value)}>
              <Select.Option value="top">顶部</Select.Option>
              <Select.Option value="middle">居中</Select.Option>
              <Select.Option value="bottom">底部</Select.Option>
            </Select>
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <ColorField label="文字颜色" value={stringOr(style.color, defaultColor)} onChange={(value) => updateField('style.color', value)} />
      <ColorField label="背景色" value={stringOr(style.background, '')} onChange={(value) => updateField('style.background', value)} />
      <BorderFields basePath="style.border" border={recordOr(style.border)} updateField={updateField} />
    </>
  );
}

function QrCodeFields({ component, updateField }: ComponentSpecificFieldsProps) {
  const style = component.style ?? {};
  return (
    <>
      <FieldLabel label="固定值">
        <Input.TextArea
          value={textInput(component.value)}
          autoSize={{ minRows: 2, maxRows: 4 }}
          placeholder="资产:{{assetCode}}"
          onChange={(value) => updateField('value', value)}
        />
      </FieldLabel>
      <FieldLabel label="绑定字段">
        <Input value={textInput(component.binding)} placeholder="assetCode" onChange={(value) => updateField('binding', value)} />
      </FieldLabel>
      <Paragraph type="secondary">固定值支持变量组合；填写绑定字段时优先使用绑定字段。</Paragraph>
      <FieldLabel label="纠错等级">
        <Select value={stringOr(component.raw.errorCorrection, 'M')} onChange={(value) => updateField('errorCorrection', value)}>
          <Select.Option value="L">L</Select.Option>
          <Select.Option value="M">M</Select.Option>
          <Select.Option value="Q">Q</Select.Option>
          <Select.Option value="H">H</Select.Option>
        </Select>
      </FieldLabel>
      <ColorField label="背景色" value={stringOr(style.background, defaultBackground)} onChange={(value) => updateField('style.background', value)} />
      <BorderFields basePath="style.border" border={recordOr(style.border)} updateField={updateField} />
    </>
  );
}

function BarcodeFields({ component, updateField }: ComponentSpecificFieldsProps) {
  const style = component.style ?? {};
  return (
    <>
      <FieldLabel label="固定值">
        <Input
          value={textInput(component.value)}
          placeholder="单号:{{waybillNo}}"
          onChange={(value) => updateField('value', value)}
        />
      </FieldLabel>
      <FieldLabel label="绑定字段">
        <Input value={textInput(component.binding)} placeholder="assetCode" onChange={(value) => updateField('binding', value)} />
      </FieldLabel>
      <Paragraph type="secondary">固定值支持变量组合；条码格式仍需能编码最终替换后的文本。</Paragraph>
      <FieldLabel label="格式">
        <Select value={stringOr(component.raw.format, 'CODE128')} onChange={(value) => updateField('format', value)}>
          <Select.Option value="CODE128">CODE128</Select.Option>
          <Select.Option value="EAN13">EAN13</Select.Option>
          <Select.Option value="CODE39">CODE39</Select.Option>
          <Select.Option value="ITF">ITF</Select.Option>
          <Select.Option value="UPC">UPC</Select.Option>
        </Select>
      </FieldLabel>
      <Checkbox checked={booleanValue(component.raw.showText)} onChange={(checked) => updateField('showText', checked)}>
        显示文本
      </Checkbox>
      <ColorField label="背景色" value={stringOr(style.background, defaultBackground)} onChange={(value) => updateField('style.background', value)} />
      <BorderFields basePath="style.border" border={recordOr(style.border)} updateField={updateField} />
    </>
  );
}

function RectFields({ component, updateField }: ComponentSpecificFieldsProps) {
  const style = component.style ?? {};
  return (
    <>
      <ColorField label="背景色" value={stringOr(style.background, '')} onChange={(value) => updateField('style.background', value)} />
      <BorderFields basePath="style.border" border={recordOr(style.border)} updateField={updateField} />
    </>
  );
}

interface TemplateFieldsProps {
  template: LabelTemplate;
  printers: PrinterInfo[];
  printerName: string;
  paperOptions: PrinterPaper[];
  printPaper: PrinterPaper;
  recommendedPaper: PrinterPaper;
  printDpi: 203 | 300 | 600;
  printScaleX: number;
  printScaleY: number;
  printPlacement: PrintPlacement;
  printOffsetXmm: number;
  printOffsetYmm: number;
  loadingPrinters: boolean;
  loadingCapabilities: boolean;
  capabilities: PrinterCapabilities | null;
  updateField: (path: string, value: unknown) => void;
  updatePrinter: (printerName: string) => void;
  updatePaper: (paperId: string) => void;
  updatePrintSettings: (patch: Partial<TemplatePrintSettings>) => void;
  refreshCapabilities: () => void;
  useRecommendedPaper: () => void;
}

function TemplateFields({
  template,
  printers,
  printerName,
  paperOptions,
  printPaper,
  recommendedPaper,
  printDpi,
  printScaleX,
  printScaleY,
  printPlacement,
  printOffsetXmm,
  printOffsetYmm,
  loadingPrinters,
  loadingCapabilities,
  capabilities,
  updateField,
  updatePrinter,
  updatePaper,
  updatePrintSettings,
  refreshCapabilities,
  useRecommendedPaper,
}: TemplateFieldsProps) {
  return (
    <Space direction="vertical" className="page-stack">
      <FieldLabel label="模板名称">
        <Input value={template.name} onChange={(value) => updateField('name', value)} />
      </FieldLabel>
      <FieldLabel label="模板模式">
        <Select value={template.mode} disabled>
          <Select.Option value="structured">结构化组件模板</Select.Option>
          <Select.Option value="html">HTML 模板</Select.Option>
        </Select>
      </FieldLabel>
      <Grid.Row gutter={[8, 8]}>
        <Grid.Col span={12}>
          <FieldLabel label="宽度 mm">
            <InputNumber value={template.size.widthMm} min={10} precision={2} onChange={(value) => updateField('size.widthMm', value)} />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="高度 mm">
            <InputNumber value={template.size.heightMm} min={10} precision={2} onChange={(value) => updateField('size.heightMm', value)} />
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <FieldLabel label="DPI">
        <Select value={template.size.dpi} onChange={(value) => updateField('size.dpi', Number(value))}>
          <Select.Option value={203}>203</Select.Option>
          <Select.Option value={300}>300</Select.Option>
          <Select.Option value={600}>600</Select.Option>
        </Select>
      </FieldLabel>
      <FieldLabel label="整体旋转">
        <Select value={template.layout.rotation ?? 0} onChange={(value) => updateField('layout.rotation', Number(value))}>
          <Select.Option value={0}>0</Select.Option>
          <Select.Option value={90}>90</Select.Option>
          <Select.Option value={180}>180</Select.Option>
          <Select.Option value={270}>270</Select.Option>
        </Select>
      </FieldLabel>
      <Space wrap>
        <Checkbox checked={template.layout.mirrorX ?? false} onChange={(checked) => updateField('layout.mirrorX', checked)}>
          水平镜像
        </Checkbox>
        <Checkbox checked={template.layout.mirrorY ?? false} onChange={(checked) => updateField('layout.mirrorY', checked)}>
          垂直镜像
        </Checkbox>
      </Space>
      <Descriptions
        size="small"
        column={1}
        data={[
          { label: '旋转后标签', value: paperLabel(recommendedPaper) },
          { label: '默认纸张', value: paperLabel(printPaper) },
          { label: '默认打印 DPI', value: printDpi },
        ]}
      />
      <FieldLabel label="默认打印机">
        <Select
          value={printerName || undefined}
          placeholder="选择模板默认打印机"
          loading={loadingPrinters}
          onChange={(value) => updatePrinter(String(value))}
        >
          {printers.map((printer) => (
            <Select.Option key={printer.name} value={printer.name}>
              {printer.name}{printer.isDefault ? '（系统默认）' : ''}
            </Select.Option>
          ))}
        </Select>
      </FieldLabel>
      <Space wrap>
        <Tag color={capabilities ? 'arcoblue' : 'gray'}>
          {capabilities ? `驱动 DPI ${capabilities.dpi.x} x ${capabilities.dpi.y}` : '未读取驱动能力'}
        </Tag>
        <Tag color="blue">驱动纸张 {capabilities?.papers.length ?? 0} 个</Tag>
        <Button
          size="mini"
          icon={<IconRefresh />}
          loading={loadingCapabilities}
          disabled={!printerName}
          onClick={refreshCapabilities}
        >
          刷新纸张
        </Button>
      </Space>
      <FieldLabel label="默认纸张">
        <Select
          value={printPaper.id}
          placeholder="选择模板默认纸张"
          loading={loadingCapabilities}
          onChange={(value) => updatePaper(String(value))}
        >
          {paperOptions.map((paper) => (
            <Select.Option key={paper.id} value={paper.id}>
              {paperLabel(paper)}
            </Select.Option>
          ))}
        </Select>
      </FieldLabel>
      <Button size="small" onClick={useRecommendedPaper}>
        使用旋转后标签尺寸作为纸张
      </Button>
      <FieldLabel label="默认打印 DPI">
        <Select
          value={printDpi}
          onChange={(value) => updatePrintSettings({ dpi: toSupportedDpi(value, printDpi) })}
        >
          <Select.Option value={203}>203</Select.Option>
          <Select.Option value={300}>300</Select.Option>
          <Select.Option value={600}>600</Select.Option>
        </Select>
      </FieldLabel>
      <Grid.Row gutter={[8, 8]}>
        <Grid.Col span={12}>
          <FieldLabel label="X 缩放">
            <InputNumber
              value={printScaleX}
              min={0.1}
              max={5}
              step={0.01}
              precision={4}
              onChange={(value) => updatePrintSettings({ scaleX: Number(value ?? 1) })}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="Y 缩放">
            <InputNumber
              value={printScaleY}
              min={0.1}
              max={5}
              step={0.01}
              precision={4}
              onChange={(value) => updatePrintSettings({ scaleY: Number(value ?? 1) })}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="X 偏移 mm">
            <InputNumber
              value={printOffsetXmm}
              min={-200}
              max={200}
              step={0.1}
              precision={3}
              onChange={(value) => updatePrintSettings({ offsetXmm: Number(value ?? 0) })}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="Y 偏移 mm">
            <InputNumber
              value={printOffsetYmm}
              min={-200}
              max={200}
              step={0.1}
              precision={3}
              onChange={(value) => updatePrintSettings({ offsetYmm: Number(value ?? 0) })}
            />
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <FieldLabel label="贴放位置">
        <Select
          value={printPlacement}
          onChange={(value) => updatePrintSettings({ placement: value as PrintPlacement })}
        >
          {placementOptions.map((option) => (
            <Select.Option key={option.value} value={option.value}>
              {option.label}
            </Select.Option>
          ))}
        </Select>
      </FieldLabel>
      <Button
        size="small"
        onClick={() => updatePrintSettings({
          scaleX: 1,
          scaleY: 1,
          offsetXmm: 0,
          offsetYmm: 0,
          placement: 'topLeft',
        })}
      >
        重置模板校准
      </Button>
    </Space>
  );
}

interface HtmlTemplateEditorProps {
  template: LabelTemplate;
  previewUrl: string;
  loadingPreview: boolean;
  updateField: (path: string, value: unknown) => void;
  onPreview: () => void;
}

function HtmlTemplateEditor({
  template,
  previewUrl,
  loadingPreview,
  updateField,
  onPreview,
}: HtmlTemplateEditorProps) {
  return (
    <Space direction="vertical" className="page-stack">
      <Paragraph type="secondary">
        HTML 模板会按标签尺寸渲染到同一张纸张画布；可以使用变量语法，例如 {'{{assetCode}}'}、{'{{receiver.name}}'}。
      </Paragraph>
      <Grid.Row gutter={[12, 12]}>
        <Grid.Col xs={24} xl={14}>
          <FieldLabel label="HTML 内容">
            <Input.TextArea
              value={template.html?.content ?? ''}
              autoSize={{ minRows: 18, maxRows: 28 }}
              placeholder="<div class=&quot;label&quot;>{{assetCode}}</div>"
              onChange={(value) => updateField('html.content', value)}
            />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col xs={24} xl={10}>
          <FieldLabel label="CSS 样式">
            <Input.TextArea
              value={template.html?.css ?? ''}
              autoSize={{ minRows: 18, maxRows: 28 }}
              placeholder=".label{width:100%;height:100%;}"
              onChange={(value) => updateField('html.css', value)}
            />
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <div className="editor-html-preview-panel">
        <Space direction="vertical" size={10} className="page-stack">
          <Space wrap className="editor-html-preview-toolbar">
            <Text className="editor-field-label">模板快速预览</Text>
            <Button size="small" icon={<IconRefresh />} loading={loadingPreview} onClick={onPreview}>
              刷新快速预览
            </Button>
          </Space>
          <Spin loading={loadingPreview}>
            {previewUrl ? (
              <div className="editor-html-preview-body">
                <img className="editor-preview-image" src={previewUrl} alt="HTML 模板快速预览" />
              </div>
            ) : (
              <Empty description="点击刷新快速预览" />
            )}
          </Spin>
        </Space>
      </div>
    </Space>
  );
}

interface FieldLabelProps {
  label: string;
  children: React.ReactNode;
}

function FieldLabel({ label, children }: FieldLabelProps) {
  return (
    <div className="editor-field-group">
      <Text className="editor-field-label">{label}</Text>
      {children}
    </div>
  );
}

interface ColorFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
}

function ColorField({ label, value, onChange }: ColorFieldProps) {
  return (
    <FieldLabel label={label}>
      <Space className="page-stack">
        <input
          className="editor-color-input"
          type="color"
          value={isHexColor(value) ? value : defaultBackground}
          onChange={(event) => onChange(event.target.value)}
        />
        <Input value={value} placeholder="#000000" onChange={onChange} />
      </Space>
    </FieldLabel>
  );
}

interface BorderFieldsProps {
  basePath: string;
  border: Record<string, unknown>;
  updateField: (path: string, value: unknown) => void;
}

function BorderFields({ basePath, border, updateField }: BorderFieldsProps) {
  const updateBorderField = (field: 'widthPx' | 'style' | 'color', value: unknown) => {
    const next = normalizeBorder({
      ...border,
      [field]: value,
    });
    updateField(basePath, next);
  };
  return (
    <>
      <Grid.Row gutter={[8, 8]}>
        <Grid.Col span={12}>
          <FieldLabel label="边框宽度">
            <InputNumber value={numberOr(border.widthPx, 0)} min={0} max={12} onChange={(value) => updateBorderField('widthPx', value)} />
          </FieldLabel>
        </Grid.Col>
        <Grid.Col span={12}>
          <FieldLabel label="边框样式">
            <Select value={stringOr(border.style, 'solid')} onChange={(value) => updateBorderField('style', value)}>
              <Select.Option value="solid">实线</Select.Option>
              <Select.Option value="dashed">虚线</Select.Option>
              <Select.Option value="dotted">点线</Select.Option>
            </Select>
          </FieldLabel>
        </Grid.Col>
      </Grid.Row>
      <ColorField label="边框颜色" value={stringOr(border.color, defaultColor)} onChange={(value) => updateBorderField('color', value)} />
    </>
  );
}

function canvasStyle(widthPx: number, heightPx: number, mmToPx: number) {
  return {
    width: widthPx,
    height: heightPx,
    '--editor-grid-1mm': `${mmToPx}px`,
    '--editor-grid-5mm': `${mmToPx * 5}px`,
  } as CSSProperties & {
    '--editor-grid-1mm': string;
    '--editor-grid-5mm': string;
  };
}

function componentStyle(component: EditorComponent, mmToPx: number): CSSProperties {
  const style = component.style ?? {};
  const border = recordOr(style.border);
  return {
    left: component.xMm * mmToPx,
    top: component.yMm * mmToPx,
    width: component.widthMm * mmToPx,
    height: component.heightMm * mmToPx,
    zIndex: component.zIndex ?? component.index,
    transform: component.rotate ? `rotate(${component.rotate}deg)` : undefined,
    display: component.visible === false ? 'none' : undefined,
    background: componentBackground(component),
    color: componentTextColor(component),
    borderWidth: numberOr(border.widthPx, component.type === 'rect' ? 1 : 0),
    borderStyle: borderStyleValue(stringOr(border.style, component.type === 'rect' ? 'solid' : 'dashed')),
    borderColor: stringOr(border.color, component.id ? '#86909c' : defaultColor),
  };
}

function renderCanvasComponent(
  component: EditorComponent,
  data: Record<string, unknown>,
  mmToPx: number,
) {
  if (component.type === 'qrcode') {
    return (
      <div className="editor-component-media editor-qrcode-preview">
        <div className="editor-qr-grid" />
        <span>{component.binding ? `{{${component.binding}}}` : resolveComponentValue(component, data) || '二维码'}</span>
      </div>
    );
  }
  if (component.type === 'barcode') {
    return (
      <div className="editor-component-media editor-barcode-preview">
        <div className="editor-barcode-lines" />
        {booleanValue(component.raw.showText) ? (
          <span>{resolveComponentValue(component, data) || component.binding || 'CODE128'}</span>
        ) : null}
      </div>
    );
  }
  if (component.type === 'rect') {
    return null;
  }

  const style = component.style ?? {};
  const value = resolveComponentValue(component, data) || componentLabel(component);
  return (
    <span
      className="editor-component-label"
      dangerouslySetInnerHTML={component.binding ? undefined : { __html: richTextToHtml(value) }}
      style={{
        justifyContent: flexAlign(stringOr(style.align, 'left')),
        alignItems: flexVerticalAlign(stringOr(style.verticalAlign, 'top')),
        fontFamily: stringOr(style.fontFamily, 'Microsoft YaHei'),
        fontSize: ptToCssPx(numberOr(style.fontSizePt, 9), mmToPx),
        fontWeight: booleanValue(style.bold) ? 700 : 400,
        fontStyle: booleanValue(style.italic) ? 'italic' : 'normal',
        lineHeight: numberOr(style.lineHeight, 1.2),
        whiteSpace: booleanValue(style.multiline) ? 'pre-wrap' : 'nowrap',
        textAlign: stringOr(style.align, 'left') as CSSProperties['textAlign'],
      }}
    >
      {component.binding ? value : null}
    </span>
  );
}

function componentLabel(component: EditorComponent) {
  if (component.type === 'qrcode') {
    return component.binding ? `二维码 {{${component.binding}}}` : '二维码';
  }
  if (component.type === 'barcode') {
    return component.binding ? `条形码 {{${component.binding}}}` : '条形码';
  }
  if (component.type === 'rect') {
    return '矩形';
  }
  if (component.text) {
    return component.text;
  }
  if (component.binding) {
    return `{{${component.binding}}}`;
  }
  return component.id || component.type || '组件';
}

function componentBackground(component: EditorComponent) {
  const style = component.style ?? {};
  if (component.type === 'text' && booleanValue(style.reverse)) {
    return '#000000';
  }
  return stringOr(style.background, component.type === 'rect' ? 'transparent' : '#ffffff');
}

function componentTextColor(component: EditorComponent) {
  const style = component.style ?? {};
  if (component.type === 'text' && booleanValue(style.reverse)) {
    return '#ffffff';
  }
  return stringOr(style.color, defaultColor);
}

function resolveComponentValue(component: EditorComponent, data: Record<string, unknown>) {
  if (component.binding) {
    return valueToText(resolveBinding(data, component.binding));
  }
  return interpolateTemplateText(component.text ?? component.value ?? '', data);
}

function resolveBinding(data: Record<string, unknown>, binding: string) {
  return binding.split('.').reduce<unknown>((current, part) => {
    if (isPlainRecord(current)) {
      return current[part];
    }
    return undefined;
  }, data);
}

function valueToText(value: unknown) {
  if (value === undefined || value === null) {
    return '';
  }
  if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') {
    return String(value);
  }
  return JSON.stringify(value);
}

function interpolateTemplateText(template: string, data: Record<string, unknown>) {
  return template.replace(/\{\{\s*([^}]+?)\s*\}\}/g, (_, binding: string) =>
    valueToText(resolveBinding(data, binding.trim())),
  );
}

function richTextToHtml(input: string) {
  let output = '';
  let index = 0;
  const markers: Array<[string, string, string]> = [
    ['++', '<u>', '</u>'],
    ['~~', '<s>', '</s>'],
    ['^', '<sup>', '</sup>'],
    ['~', '<sub>', '</sub>'],
  ];

  while (index < input.length) {
    if (input[index] === '\\') {
      output += escapeHtml(input[index + 1] ?? '\\');
      index += input[index + 1] ? 2 : 1;
      continue;
    }

    const match = markers
      .map(([marker, openTag, closeTag]) => ({
        marker,
        openTag,
        closeTag,
        end: findClosingMarker(input, marker, index + marker.length),
      }))
      .find(({ marker, end }) => input.startsWith(marker, index) && end >= 0);

    if (match) {
      output += match.openTag;
      output += escapeHtml(input.slice(index + match.marker.length, match.end));
      output += match.closeTag;
      index = match.end + match.marker.length;
      continue;
    }

    output += escapeHtml(input[index]);
    index += 1;
  }

  return output;
}

function findClosingMarker(input: string, marker: string, start: number) {
  let index = start;
  while (index < input.length) {
    if (input[index] === '\\') {
      index += 2;
      continue;
    }
    if (input.startsWith(marker, index)) {
      return index;
    }
    index += 1;
  }
  return -1;
}

function escapeHtml(input: string) {
  return input
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function flexAlign(align: string) {
  if (align === 'center') {
    return 'center';
  }
  if (align === 'right') {
    return 'flex-end';
  }
  return 'flex-start';
}

function flexVerticalAlign(align: string) {
  if (align === 'middle') {
    return 'center';
  }
  if (align === 'bottom') {
    return 'flex-end';
  }
  return 'flex-start';
}

function ptToCssPx(pt: number, mmToPx: number) {
  return Math.max(8, (pt / 72) * 25.4 * mmToPx);
}

function componentSummary(component: EditorComponent) {
  if (component.text) {
    return component.text;
  }
  if (component.binding) {
    return `绑定：${component.binding}`;
  }
  if (component.value) {
    return `固定值：${component.value}`;
  }
  return `${component.widthMm}mm x ${component.heightMm}mm`;
}

function componentTypeName(type: unknown) {
  const value = String(type);
  const names: Record<string, string> = {
    text: '文本',
    qrcode: '二维码',
    barcode: '条形码',
    rect: '矩形',
    image: '图片',
    html: 'HTML',
  };
  return names[value] ?? value;
}

function componentColor(type: unknown) {
  const value = String(type);
  const colors: Record<string, string> = {
    text: 'blue',
    qrcode: 'green',
    barcode: 'orange',
    rect: 'gray',
    image: 'purple',
    html: 'arcoblue',
  };
  return colors[value] ?? 'gray';
}

function normalizeComponent(component: Record<string, unknown>, index: number): EditorComponent {
  const style = recordOr(component.style);
  return {
    id: textValue(component.id) === '未绑定' ? 'component' : textValue(component.id),
    type: textValue(component.type) === '未绑定' ? 'unknown' : textValue(component.type),
    xMm: numberValue(component.xMm),
    yMm: numberValue(component.yMm),
    widthMm: numberValue(component.widthMm),
    heightMm: numberValue(component.heightMm),
    name: stringValue(component.name),
    rotate: optionalNumber(component.rotate),
    visible: typeof component.visible === 'boolean' ? component.visible : true,
    zIndex: optionalNumber(component.zIndex),
    text: stringValue(component.text),
    binding: stringValue(component.binding),
    value: stringValue(component.value),
    style,
    locked: booleanValue(component.locked),
    raw: component,
    index,
  };
}

function createComponent(type: ComponentType, template: LabelTemplate): Record<string, unknown> {
  const id = nextComponentId(type);
  const base = {
    id,
    type,
    xMm: 2,
    yMm: 2,
    widthMm: Math.min(24, template.size.widthMm - 4),
    heightMm: Math.min(8, template.size.heightMm - 4),
    visible: true,
    zIndex: template.components.length,
  };
  if (type === 'text') {
    return {
      ...base,
      text: '新文本',
      binding: '',
      style: {
        fontSizePt: 9,
        fontFamily: 'Microsoft YaHei',
        autoFit: true,
        bold: false,
        italic: false,
        reverse: false,
        multiline: false,
        align: 'left',
        verticalAlign: 'top',
        color: defaultColor,
      },
    };
  }
  if (type === 'qrcode') {
    return {
      ...base,
      widthMm: 12,
      heightMm: 12,
      value: '',
      binding: 'assetCode',
      errorCorrection: 'M',
      style: {
        background: defaultBackground,
        border: normalizeBorder({}),
      },
    };
  }
  if (type === 'barcode') {
    return {
      ...base,
      widthMm: Math.min(32, template.size.widthMm - 4),
      heightMm: 8,
      value: '',
      binding: 'assetCode',
      format: 'CODE128',
      showText: true,
      style: {
        background: defaultBackground,
        border: normalizeBorder({}),
      },
    };
  }
  return {
    ...base,
    widthMm: Math.min(24, template.size.widthMm - 4),
    heightMm: Math.min(10, template.size.heightMm - 4),
    style: {
      border: {
        widthPx: 1,
        color: defaultColor,
        style: 'solid',
      },
    },
  };
}

function nextComponentId(type: string) {
  return `${componentType(type)}_${Date.now()}`;
}

function componentType(type: unknown): ComponentType {
  if (type === 'qrcode' || type === 'barcode' || type === 'rect') {
    return type;
  }
  return 'text';
}

function layerTargetIndex(direction: 'up' | 'down' | 'top' | 'bottom', index: number, lengthAfterRemove: number) {
  if (direction === 'top') {
    return lengthAfterRemove;
  }
  if (direction === 'bottom') {
    return 0;
  }
  if (direction === 'up') {
    return Math.min(index + 1, lengthAfterRemove);
  }
  return Math.max(index - 1, 0);
}

function setNestedValue(
  target: Record<string, unknown>,
  path: string,
  value: unknown,
  root: Record<string, unknown> = target,
): Record<string, unknown> {
  const parts = path.split('.');
  const next = cloneRecord(target);
  let cursor: Record<string, unknown> = next;
  for (const part of parts.slice(0, -1)) {
    cursor[part] = recordOr(cursor[part]);
    cursor = cursor[part] as Record<string, unknown>;
  }
  const last = parts[parts.length - 1];
  if (value === undefined || value === '') {
    delete cursor[last];
  } else if (path.endsWith('.border') || path === 'style.border') {
    cursor[last] = normalizeBorder(value);
  } else {
    cursor[last] = value;
  }
  if (path.startsWith('style.border.')) {
    ensureBorderAtPath(next, path, root);
  }
  return next;
}

function setTemplateNestedValue(template: LabelTemplate, path: string, value: unknown): LabelTemplate {
  const next = cloneRecord(template as unknown as Record<string, unknown>);
  return setNestedValue(next, path, normalizeEmpty(value)) as unknown as LabelTemplate;
}

function resolveTemplatePrintPaper(
  settings: TemplatePrintSettings | undefined,
  papers: PrinterPaper[],
  fallback: PrinterPaper,
) {
  if (settings?.paperId) {
    const byId = findPaperById(papers, settings.paperId);
    if (byId) {
      return byId;
    }
  }
  if (settings?.paperWidthMm && settings.paperHeightMm) {
    const bySize = findPaperBySize(papers, settings.paperWidthMm, settings.paperHeightMm);
    if (bySize) {
      return bySize;
    }
    return {
      id: settings.paperId || paperSizeKey(settings.paperWidthMm, settings.paperHeightMm),
      name: settings.paperName || `${formatMm(settings.paperWidthMm)}mm x ${formatMm(settings.paperHeightMm)}mm`,
      widthMm: settings.paperWidthMm,
      heightMm: settings.paperHeightMm,
      source: 'template',
    };
  }
  return fallback;
}

function uniquePapers(papers: PrinterPaper[], extraPaper: PrinterPaper | null) {
  const result = new Map<string, PrinterPaper>();
  [...papers, ...(extraPaper ? [extraPaper] : [])].forEach((paper) => {
    const key = `${paper.id}_${paperSizeKey(paper.widthMm, paper.heightMm)}`;
    if (!result.has(key)) {
      result.set(key, paper);
    }
  });
  return [...result.values()];
}

function cleanPrintSettings(settings: TemplatePrintSettings): TemplatePrintSettings | undefined {
  const next: TemplatePrintSettings = {};
  if (settings.printerName?.trim()) {
    next.printerName = settings.printerName.trim();
  }
  if (settings.paperId?.trim()) {
    next.paperId = settings.paperId.trim();
  }
  if (settings.paperName?.trim()) {
    next.paperName = settings.paperName.trim();
  }
  if (typeof settings.paperWidthMm === 'number' && settings.paperWidthMm > 0) {
    next.paperWidthMm = roundMm(settings.paperWidthMm);
  }
  if (typeof settings.paperHeightMm === 'number' && settings.paperHeightMm > 0) {
    next.paperHeightMm = roundMm(settings.paperHeightMm);
  }
  if (settings.dpi) {
    next.dpi = settings.dpi;
  }
  if (typeof settings.scaleX === 'number' && Number.isFinite(settings.scaleX) && settings.scaleX > 0) {
    next.scaleX = settings.scaleX;
  }
  if (typeof settings.scaleY === 'number' && Number.isFinite(settings.scaleY) && settings.scaleY > 0) {
    next.scaleY = settings.scaleY;
  }
  if (settings.placement?.trim()) {
    next.placement = settings.placement;
  }
  if (typeof settings.offsetXmm === 'number' && Number.isFinite(settings.offsetXmm)) {
    next.offsetXmm = roundMm(settings.offsetXmm);
  }
  if (typeof settings.offsetYmm === 'number' && Number.isFinite(settings.offsetYmm)) {
    next.offsetYmm = roundMm(settings.offsetYmm);
  }
  return Object.keys(next).length ? next : undefined;
}

function cloneRecord(value: Record<string, unknown>) {
  return JSON.parse(JSON.stringify(value)) as Record<string, unknown>;
}

function formatTemplateJson(template: LabelTemplate) {
  return JSON.stringify(template, null, 2);
}

function parseTemplateJsonDraft(value: string): LabelTemplate {
  let parsed: unknown;
  try {
    parsed = JSON.parse(value);
  } catch (error) {
    throw new Error(error instanceof SyntaxError ? `JSON 语法错误：${error.message}` : '标签 JSON 解析失败');
  }

  if (!isPlainRecord(parsed)) {
    throw new Error('标签 JSON 必须是对象');
  }

  const template = parsed as Partial<LabelTemplate> & Record<string, unknown>;
  if (!isNonEmptyString(template.id)) {
    throw new Error('标签 JSON 缺少 id');
  }
  if (!isNonEmptyString(template.name)) {
    throw new Error('标签 JSON 缺少 name');
  }
  if (template.mode !== 'structured' && template.mode !== 'html') {
    throw new Error('标签 JSON 的 mode 必须是 structured 或 html');
  }
  if (!isPlainRecord(template.size)) {
    throw new Error('标签 JSON 缺少 size');
  }
  const size = template.size as Record<string, unknown>;
  if (!isPositiveNumber(size.widthMm) || !isPositiveNumber(size.heightMm)) {
    throw new Error('标签 JSON 的 size.widthMm 和 size.heightMm 必须大于 0');
  }
  if (size.dpi !== 203 && size.dpi !== 300 && size.dpi !== 600) {
    throw new Error('标签 JSON 的 size.dpi 只能是 203、300 或 600');
  }
  if (!isPlainRecord(template.layout)) {
    throw new Error('标签 JSON 缺少 layout');
  }
  if (!Array.isArray(template.params)) {
    throw new Error('标签 JSON 的 params 必须是数组');
  }
  if (!Array.isArray(template.components)) {
    throw new Error('标签 JSON 的 components 必须是数组');
  }
  if (!template.components.every(isPlainRecord)) {
    throw new Error('标签 JSON 的 components 每一项都必须是对象');
  }
  if (template.mode === 'html' && template.html !== undefined && !isPlainRecord(template.html)) {
    throw new Error('HTML 模板的 html 字段必须是对象');
  }
  if (template.testData !== undefined) {
    if (!Array.isArray(template.testData) || !template.testData.every(isPlainRecord)) {
      throw new Error('标签 JSON 的 testData 必须是对象数组');
    }
  }

  return {
    ...template,
    layout: template.layout,
    params: template.params,
    components: template.components,
    createdAt: isNonEmptyString(template.createdAt) ? template.createdAt : new Date().toISOString(),
    updatedAt: isNonEmptyString(template.updatedAt) ? template.updatedAt : new Date().toISOString(),
  } as LabelTemplate;
}

function resolveSelectedComponentId(template: LabelTemplate, currentId: string) {
  if (template.mode === 'html') {
    return '';
  }
  const ids = template.components.map((component) => String(component.id ?? ''));
  return ids.includes(currentId) ? currentId : ids[0] ?? '';
}

function recordOr(value: unknown): Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    ? { ...(value as Record<string, unknown>) }
    : {};
}

function normalizeEmpty(value: unknown) {
  return typeof value === 'string' && value.trim() === '' ? undefined : value;
}

function normalizeBorder(value: unknown): Record<string, unknown> {
  const border = recordOr(value);
  return {
    widthPx: numberOr(border.widthPx, 0),
    color: stringOr(border.color, defaultColor),
    style: stringOr(border.style, 'solid'),
  };
}

function ensureBorderAtPath(
  target: Record<string, unknown>,
  path: string,
  originalRoot: Record<string, unknown>,
) {
  const borderPath = path.split('.').slice(0, -1);
  let cursor: Record<string, unknown> = target;
  let originalCursor: Record<string, unknown> = originalRoot;
  for (const part of borderPath) {
    cursor[part] = recordOr(cursor[part]);
    cursor = cursor[part] as Record<string, unknown>;
    originalCursor = recordOr(originalCursor[part]);
  }
  cursor.widthPx = numberOr(cursor.widthPx, numberOr(originalCursor.widthPx, 0));
  cursor.color = stringOr(cursor.color, stringOr(originalCursor.color, defaultColor));
  cursor.style = stringOr(cursor.style, stringOr(originalCursor.style, 'solid'));
}

function numberValue(value: unknown) {
  return typeof value === 'number' && Number.isFinite(value) ? value : 0;
}

function optionalNumber(value: unknown) {
  return typeof value === 'number' && Number.isFinite(value) ? value : undefined;
}

function numberOr(value: unknown, fallback: number) {
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback;
}

function booleanValue(value: unknown) {
  return value === true;
}

function stringValue(value: unknown) {
  return typeof value === 'string' && value ? value : undefined;
}

function stringOr(value: unknown, fallback: string) {
  return typeof value === 'string' && value ? value : fallback;
}

function borderStyleValue(value: string): CSSProperties['borderStyle'] {
  if (value === 'dashed' || value === 'dotted' || value === 'none') {
    return value;
  }
  return 'solid';
}

function formatMm(value: number) {
  return Number.isInteger(value) ? String(value) : value.toFixed(2).replace(/\.?0+$/, '');
}

function textValue(value: unknown) {
  return typeof value === 'string' && value ? value : '未绑定';
}

function textInput(value: unknown) {
  return typeof value === 'string' ? value : '';
}

function resolveTemplateTestData(template: LabelTemplate): Array<Record<string, unknown>> {
  if (Array.isArray(template.testData) && template.testData.length > 0 && template.testData.every(isPlainRecord)) {
    return template.testData;
  }
  return fallbackTestData;
}

function formatTestData(items: Array<Record<string, unknown>>) {
  return JSON.stringify(items.length === 1 ? items[0] : items, null, 2);
}

function parseTestDataItems(value: string): Array<Record<string, unknown>> {
  const parsed = JSON.parse(value) as unknown;
  if (Array.isArray(parsed)) {
    if (parsed.length === 0) {
      throw new Error('测试数据数组不能为空');
    }
    if (!parsed.every(isPlainRecord)) {
      throw new Error('测试数据数组的每一项都必须是 JSON 对象');
    }
    return parsed;
  }
  if (isPlainRecord(parsed)) {
    return [parsed];
  }
  throw new Error('测试数据必须是 JSON 对象或对象数组');
}

function summarizeTestData(value: string) {
  try {
    const items = parseTestDataItems(value);
    return {
      ok: true,
      text: items.length === 1 ? '单条数据' : `批量数据 ${items.length} 条`,
    };
  } catch {
    return {
      ok: false,
      text: '测试数据格式有误',
    };
  }
}

function firstTestDataOrEmpty(value: string): Record<string, unknown> {
  try {
    return parseTestDataItems(value)[0];
  } catch {
    return {};
  }
}

function isPlainRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isNonEmptyString(value: unknown): value is string {
  return typeof value === 'string' && value.trim().length > 0;
}

function isPositiveNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value) && value > 0;
}

function isHexColor(value: string) {
  return /^#[0-9a-fA-F]{6}$/.test(value);
}

function clamp(value: number, min: number, max: number) {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

function snapToGrid(value: number, gridMm: number) {
  return Math.round(value / gridMm) * gridMm;
}

function roundMm(value: number) {
  return Number(value.toFixed(2));
}
