import {
  Button,
  Card,
  Descriptions,
  Empty,
  Grid,
  Input,
  InputNumber,
  List,
  Message,
  Select,
  Space,
  Spin,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconEye, IconPrinter, IconRobot, IconSave } from '@arco-design/web-react/icon';
import type { CSSProperties } from 'react';
import { useEffect, useMemo, useRef, useState } from 'react';
import {
  createPrintJob,
  generateTemplate,
  getTemplates,
  previewTemplate,
  saveTemplate,
} from '../api/client';
import type { LabelTemplate } from '../api/types';

const { Paragraph, Text } = Typography;
const canvasWidthPx = 560;
const minComponentSizeMm = 2;

interface EditorComponent {
  id: string;
  type: string;
  xMm: number;
  yMm: number;
  widthMm: number;
  heightMm: number;
  text?: string;
  binding?: string;
}

type ResizeHandle = 'east' | 'south' | 'southEast';
type GeometryField = 'xMm' | 'yMm' | 'widthMm' | 'heightMm';

export function TemplateEditor() {
  const [templates, setTemplates] = useState<LabelTemplate[]>([]);
  const [activeTemplateId, setActiveTemplateId] = useState('');
  const [selectedComponentId, setSelectedComponentId] = useState('');
  const [dirty, setDirty] = useState(false);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loadingTemplates, setLoadingTemplates] = useState(false);
  const [loadingPreview, setLoadingPreview] = useState(false);
  const [savingLayout, setSavingLayout] = useState(false);
  const [printingTest, setPrintingTest] = useState(false);
  const [generating, setGenerating] = useState(false);
  const canvasRef = useRef<HTMLDivElement | null>(null);
  const [printerName, setPrinterName] = useState('Microsoft Print to PDF');
  const [testData, setTestData] = useState(
    JSON.stringify(
      {
        assetCode: 'FA-2026-0001',
        assetName: 'ThinkPad X1',
        department: 'IT 部门',
      },
      null,
      2,
    ),
  );

  const activeTemplate = templates.find((template) => template.id === activeTemplateId);
  const components = useMemo(() => activeTemplate?.components.map(normalizeComponent) ?? [], [activeTemplate]);
  const selectedComponent = components.find((component) => component.id === selectedComponentId);
  const canvasMetrics = useMemo(() => {
    if (!activeTemplate) {
      return null;
    }
    const mmToPx = canvasWidthPx / activeTemplate.size.widthMm;
    return {
      widthPx: canvasWidthPx,
      heightPx: activeTemplate.size.heightMm * mmToPx,
      mmToPx,
    };
  }, [activeTemplate]);

  useEffect(() => {
    void loadTemplates();
  }, []);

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

  async function saveLayout() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }

    setSavingLayout(true);
    try {
      const template = {
        ...activeTemplate,
        updatedAt: new Date().toISOString(),
      };
      await saveTemplate(template);
      setDirty(false);
      Message.success('模板布局已保存');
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
      data = JSON.parse(testData) as Record<string, unknown>;
    } catch {
      Message.error('测试数据必须是合法 JSON 对象');
      return;
    }

    setLoadingPreview(true);
    try {
      const response = await previewTemplate({
        templateId: activeTemplate.id,
        data,
        options: { debugGrid: true },
      });
      setPreviewUrl(response.dataUrl);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成预览失败');
    } finally {
      setLoadingPreview(false);
    }
  }

  async function printTestLabel() {
    if (!activeTemplate) {
      Message.warning('请先选择模板');
      return;
    }
    if (!printerName.trim()) {
      Message.warning('请先填写打印机名称');
      return;
    }

    let data: Record<string, unknown>;
    try {
      data = JSON.parse(testData) as Record<string, unknown>;
    } catch {
      Message.error('测试数据必须是合法 JSON 对象');
      return;
    }

    setPrintingTest(true);
    try {
      const job = await createPrintJob({
        printerName,
        templateId: activeTemplate.id,
        copies: 1,
        data: [data],
        options: {
          debugGrid: true,
          dpi: activeTemplate.size.dpi,
          paper: {
            widthMm: activeTemplate.size.widthMm,
            heightMm: activeTemplate.size.heightMm,
          },
          rotation: activeTemplate.layout.rotation,
          mirrorX: activeTemplate.layout.mirrorX,
          mirrorY: activeTemplate.layout.mirrorY,
        },
      });
      Message.success(`测试打印任务已提交：${job.jobId}`);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '提交测试打印失败');
    } finally {
      setPrintingTest(false);
    }
  }

  function moveComponent(componentId: string, nextXmm: number, nextYmm: number) {
    if (!activeTemplate) {
      return;
    }
    const nextTemplate = {
      ...activeTemplate,
      components: activeTemplate.components.map((component) => {
        if (component.id !== componentId) {
          return component;
        }
        return {
          ...component,
          xMm: roundMm(nextXmm),
          yMm: roundMm(nextYmm),
        };
      }),
    };

    setTemplates((current) =>
      current.map((template) => (template.id === nextTemplate.id ? nextTemplate : template)),
    );
    setDirty(true);
  }

  function resizeComponent(componentId: string, nextWidthMm: number, nextHeightMm: number) {
    if (!activeTemplate) {
      return;
    }

    const nextTemplate = {
      ...activeTemplate,
      components: activeTemplate.components.map((rawComponent) => {
        const component = normalizeComponent(rawComponent);
        if (component.id !== componentId) {
          return rawComponent;
        }

        return {
          ...rawComponent,
          widthMm: roundMm(clamp(nextWidthMm, minComponentSizeMm, activeTemplate.size.widthMm - component.xMm)),
          heightMm: roundMm(clamp(nextHeightMm, minComponentSizeMm, activeTemplate.size.heightMm - component.yMm)),
        };
      }),
    };

    setTemplates((current) =>
      current.map((template) => (template.id === nextTemplate.id ? nextTemplate : template)),
    );
    setDirty(true);
  }

  function updateSelectedComponentGeometry(field: GeometryField, value: unknown) {
    if (!activeTemplate || !selectedComponent) {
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

  function startDrag(component: EditorComponent, event: React.PointerEvent<HTMLElement>) {
    if (!activeTemplate || !canvasMetrics || !canvasRef.current) {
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
    if (!activeTemplate || !canvasMetrics) {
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
            <Button icon={<IconRobot />} loading={generating} onClick={generateAssetTemplate}>
              AI 生成固定资产模板
            </Button>
            <Paragraph type="secondary">拖动画布组件默认按 1mm 吸附，按住 Shift 按 5mm 吸附。</Paragraph>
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
                  <Space>
                    <Tag color={componentColor(component.type)}>
                      {componentTypeName(component.type)}
                    </Tag>
                    <Text>{component.id}</Text>
                  </Space>
                </List.Item>
              )}
            />
          </Space>
        </Card>
      </Grid.Col>
      <Grid.Col xs={24} lg={12}>
        <Card
          title="标签画布"
          className="editor-panel"
          extra={
            <Space>
              <Button icon={<IconEye />} loading={loadingPreview} onClick={loadPreview}>
                预览
              </Button>
              <Button icon={<IconPrinter />} loading={printingTest} onClick={printTestLabel}>
                测试打印
              </Button>
              <Button icon={<IconSave />} loading={savingLayout} disabled={!dirty} onClick={saveLayout}>
                保存布局
              </Button>
            </Space>
          }
        >
          <Spin loading={loadingTemplates}>
            {activeTemplate && canvasMetrics ? (
              <div className="editor-canvas-wrap">
                <div
                  className="editor-label-canvas"
                  ref={canvasRef}
                  style={canvasStyle(canvasMetrics.widthPx, canvasMetrics.heightPx, canvasMetrics.mmToPx)}
                >
                  {components.map((component) => (
                    <div
                      key={component.id}
                      className={
                        component.id === selectedComponentId
                          ? 'editor-component editor-component-selected'
                          : 'editor-component'
                      }
                      role="button"
                      tabIndex={0}
                      style={componentStyle(component, canvasMetrics.mmToPx)}
                      onPointerDown={(event) => startDrag(component, event)}
                    >
                      <span className="editor-component-label">{componentLabel(component)}</span>
                      {component.id === selectedComponentId ? (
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
        </Card>
        {previewUrl ? (
          <Card title="预览 PNG" className="editor-panel">
            <img className="editor-preview-image" src={previewUrl} alt="模板预览" />
          </Card>
        ) : null}
      </Grid.Col>
      <Grid.Col xs={24} lg={6}>
        <Card title="属性面板" className="editor-panel">
          {selectedComponent && activeTemplate ? (
            <Space direction="vertical" className="page-stack">
              <Descriptions
                size="small"
                column={1}
                data={[
                  { label: '组件 ID', value: selectedComponent.id },
                  { label: '类型', value: componentTypeName(selectedComponent.type) },
                  { label: '绑定字段', value: textValue(selectedComponent.binding) },
                ]}
              />
              <Grid.Row gutter={[8, 8]}>
                <Grid.Col span={12}>
                  <Text className="editor-field-label">X mm</Text>
                  <InputNumber
                    value={selectedComponent.xMm}
                    min={0}
                    max={activeTemplate.size.widthMm - selectedComponent.widthMm}
                    precision={2}
                    onChange={(value) => updateSelectedComponentGeometry('xMm', value)}
                  />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Text className="editor-field-label">Y mm</Text>
                  <InputNumber
                    value={selectedComponent.yMm}
                    min={0}
                    max={activeTemplate.size.heightMm - selectedComponent.heightMm}
                    precision={2}
                    onChange={(value) => updateSelectedComponentGeometry('yMm', value)}
                  />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Text className="editor-field-label">宽度 mm</Text>
                  <InputNumber
                    value={selectedComponent.widthMm}
                    min={minComponentSizeMm}
                    max={activeTemplate.size.widthMm - selectedComponent.xMm}
                    precision={2}
                    onChange={(value) => updateSelectedComponentGeometry('widthMm', value)}
                  />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Text className="editor-field-label">高度 mm</Text>
                  <InputNumber
                    value={selectedComponent.heightMm}
                    min={minComponentSizeMm}
                    max={activeTemplate.size.heightMm - selectedComponent.yMm}
                    precision={2}
                    onChange={(value) => updateSelectedComponentGeometry('heightMm', value)}
                  />
                </Grid.Col>
              </Grid.Row>
            </Space>
          ) : (
            <Empty description="请选择组件" />
          )}
        </Card>
        <Card title="测试数据" className="editor-panel">
          <Paragraph type="secondary">预览时会使用这份 JSON 数据绑定变量。</Paragraph>
          <Input
            value={printerName}
            placeholder="打印机名称"
            onChange={setPrinterName}
            style={{ marginBottom: 12 }}
          />
          <Input.TextArea
            value={testData}
            autoSize={{ minRows: 8, maxRows: 14 }}
            onChange={setTestData}
          />
        </Card>
      </Grid.Col>
    </Grid.Row>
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
  return {
    left: component.xMm * mmToPx,
    top: component.yMm * mmToPx,
    width: component.widthMm * mmToPx,
    height: component.heightMm * mmToPx,
  };
}

function componentLabel(component: EditorComponent) {
  if (component.text) {
    return component.text;
  }
  if (component.binding) {
    return `{{${component.binding}}}`;
  }
  return component.id || component.type || '组件';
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

function numberValue(value: unknown) {
  return typeof value === 'number' && Number.isFinite(value) ? value : 0;
}

function textValue(value: unknown) {
  return typeof value === 'string' && value ? value : '未绑定';
}

function normalizeComponent(component: Record<string, unknown>): EditorComponent {
  return {
    id: textValue(component.id) === '未绑定' ? 'component' : textValue(component.id),
    type: textValue(component.type) === '未绑定' ? 'unknown' : textValue(component.type),
    xMm: numberValue(component.xMm),
    yMm: numberValue(component.yMm),
    widthMm: numberValue(component.widthMm),
    heightMm: numberValue(component.heightMm),
    text: typeof component.text === 'string' ? component.text : undefined,
    binding: typeof component.binding === 'string' ? component.binding : undefined,
  };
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
