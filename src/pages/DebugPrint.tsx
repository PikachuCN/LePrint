import {
  Button,
  Form,
  Grid,
  Image,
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
import { useEffect, useState } from 'react';
import {
  createPrintJob,
  exportRenderedPng,
  getCalibration,
  previewTemplate,
  saveCalibration,
} from '../api/client';
import type { PrinterCalibration, TemplatePreviewRequest } from '../api/types';

const { Paragraph } = Typography;
const labelSize = {
  widthMm: 50,
  heightMm: 30,
};
const printableArea = {
  leftMm: 1,
  topMm: 1,
  widthMm: 48,
  heightMm: 28,
};
const debugComponents = [
  { id: 'title', xMm: 2, yMm: 2, widthMm: 32, heightMm: 5 },
  { id: 'assetName', xMm: 2, yMm: 8, widthMm: 32, heightMm: 6 },
  { id: 'assetCode', xMm: 2, yMm: 15, widthMm: 32, heightMm: 5 },
  { id: 'department', xMm: 2, yMm: 21, widthMm: 32, heightMm: 5 },
  { id: 'qr', xMm: 36, yMm: 5, widthMm: 12, heightMm: 12 },
  { id: 'border', xMm: 0.5, yMm: 0.5, widthMm: 49, heightMm: 29 },
];
const canvasWidthPx = 560;
const mmToCanvasPx = canvasWidthPx / labelSize.widthMm;
const canvasHeightPx = labelSize.heightMm * mmToCanvasPx;
const canvasStyle: CSSProperties & {
  '--debug-grid-1mm': string;
  '--debug-grid-5mm': string;
} = {
  width: canvasWidthPx,
  height: canvasHeightPx,
  '--debug-grid-1mm': `${mmToCanvasPx}px`,
  '--debug-grid-5mm': `${mmToCanvasPx * 5}px`,
};
const defaultCalibration: PrinterCalibration = {
  printerName: 'Microsoft Print to PDF',
  paperKey: '50x30',
  dpi: 203,
  offsetXmm: 0,
  offsetYmm: 0,
  scaleX: 1,
  scaleY: 1,
  rotation: 0,
  mirrorX: false,
  mirrorY: false,
  updatedAt: new Date().toISOString(),
};

export function DebugPrint() {
  const [debugGrid, setDebugGrid] = useState(true);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loading, setLoading] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [savingCalibration, setSavingCalibration] = useState(false);
  const [printingCalibration, setPrintingCalibration] = useState(false);
  const [calibration, setCalibration] = useState<PrinterCalibration>(defaultCalibration);

  useEffect(() => {
    async function loadDefaultCalibration() {
      try {
        const response = await getCalibration(
          defaultCalibration.printerName,
          defaultCalibration.paperKey,
          defaultCalibration.dpi,
        );
        setCalibration(response);
      } catch (error) {
        Message.error(error instanceof Error ? error.message : '读取校准参数失败');
      }
    }

    void loadDefaultCalibration();
  }, []);

  function buildPreviewRequest(): TemplatePreviewRequest {
    return {
      templateId: 'asset-50x30',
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
      },
    };
  }

  async function handleSaveCalibration() {
    setSavingCalibration(true);
    try {
      const response = await saveCalibration({
        ...calibration,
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

  function resetCalibration() {
    setCalibration({
      ...defaultCalibration,
      printerName: calibration.printerName,
      paperKey: calibration.paperKey,
      dpi: calibration.dpi,
      updatedAt: new Date().toISOString(),
    });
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
      Message.warning('请先填写打印机名称');
      return;
    }

    setPrintingCalibration(true);
    try {
      const job = await createPrintJob({
        printerName: calibration.printerName,
        templateId: 'asset-50x30',
        copies: 1,
        data: [
          {
            assetCode: 'CAL-50x30',
            assetName: '校准测试',
            department: calibration.paperKey,
          },
        ],
        options: {
          debugGrid: true,
          dpi: calibration.dpi,
          paper: {
            widthMm: labelSize.widthMm,
            heightMm: labelSize.heightMm,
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
      <Paragraph>当前可生成内置固定资产模板预览 PNG，并导出经过 BitmapOps 处理后的最终 PNG。</Paragraph>
      <Grid.Row gutter={[16, 16]}>
        <Grid.Col xs={24} lg={12}>
          <Form layout="vertical" className="calibration-form">
            <Form.Item label="打印机">
              <Input
                value={calibration.printerName}
                onChange={(value) => updateCalibration({ printerName: value })}
              />
            </Form.Item>
            <Form.Item label="纸张标识">
              <Input
                value={calibration.paperKey}
                onChange={(value) => updateCalibration({ paperKey: value })}
              />
            </Form.Item>
            <Grid.Row gutter={12}>
              <Grid.Col span={8}>
                <Form.Item label="DPI">
                  <Select
                    value={calibration.dpi}
                    onChange={(value) => updateCalibration({ dpi: value })}
                  >
                    <Select.Option value={203}>203</Select.Option>
                    <Select.Option value={300}>300</Select.Option>
                    <Select.Option value={600}>600</Select.Option>
                  </Select>
                </Form.Item>
              </Grid.Col>
              <Grid.Col span={8}>
                <Form.Item label="X 偏移 mm">
                  <InputNumber
                    value={calibration.offsetXmm}
                    step={0.1}
                    precision={2}
                    onChange={(value) => updateCalibration({ offsetXmm: Number(value ?? 0) })}
                  />
                </Form.Item>
              </Grid.Col>
              <Grid.Col span={8}>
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
              <Grid.Col span={8}>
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
              <Grid.Col span={8}>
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
              <Grid.Col span={8}>
                <Form.Item label="旋转">
                  <Select
                    value={calibration.rotation}
                    onChange={(value) => updateCalibration({ rotation: value })}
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
        <Grid.Col xs={24} lg={12}>
          <div className="debug-canvas-panel">
            <Space className="debug-canvas-toolbar" wrap>
              <Tag color="blue">标签 50mm x 30mm</Tag>
              <Tag color="green">1mm 网格</Tag>
              <Tag color="orange">5mm 加粗</Tag>
              <Tag color="purple">可打印区域</Tag>
            </Space>
            <div className="debug-canvas-scroll">
              <div
                className="debug-label-canvas"
                style={canvasStyle}
              >
                <div
                  className="debug-printable-area"
                  style={mmRectStyle(printableArea)}
                  aria-label="可打印区域"
                />
                {debugComponents.map((component) => (
                  <div
                    key={component.id}
                    className="debug-component-box"
                    style={mmRectStyle(component)}
                  >
                    <span>{component.id}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </Grid.Col>
      </Grid.Row>
      <Space>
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
        <Image
          width={400}
          src={previewUrl}
          alt="固定资产标签预览"
          style={{ border: '1px solid #e5e6eb', background: '#fff' }}
        />
      ) : null}
    </Space>
  );
}

function downloadDataUrl(dataUrl: string, fileName: string) {
  const link = document.createElement('a');
  link.href = dataUrl;
  link.download = fileName;
  link.click();
}

function mmRectStyle(rect: {
  xMm?: number;
  yMm?: number;
  leftMm?: number;
  topMm?: number;
  widthMm: number;
  heightMm: number;
}) {
  const leftMm = rect.xMm ?? rect.leftMm ?? 0;
  const topMm = rect.yMm ?? rect.topMm ?? 0;

  return {
    left: leftMm * mmToCanvasPx,
    top: topMm * mmToCanvasPx,
    width: rect.widthMm * mmToCanvasPx,
    height: rect.heightMm * mmToCanvasPx,
  };
}
