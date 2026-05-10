import { Button, Image, Message, Space, Switch, Typography } from '@arco-design/web-react';
import { IconDownload, IconPrinter, IconRefresh, IconSave } from '@arco-design/web-react/icon';
import { useState } from 'react';
import { exportRenderedPng, previewTemplate } from '../api/client';
import type { TemplatePreviewRequest } from '../api/types';

const { Paragraph } = Typography;

export function DebugPrint() {
  const [debugGrid, setDebugGrid] = useState(true);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loading, setLoading] = useState(false);
  const [exporting, setExporting] = useState(false);

  function buildPreviewRequest(): TemplatePreviewRequest {
    return {
        templateId: 'asset-50x30',
        data: {
          assetCode: 'FA-2026-0001',
          assetName: 'ThinkPad X1',
          department: 'IT 部门',
        },
        options: { debugGrid },
      };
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

  return (
    <Space direction="vertical" className="page-stack">
      <Paragraph>当前可生成内置固定资产模板预览 PNG，并导出经过 BitmapOps 处理后的最终 PNG。</Paragraph>
      <Space>
        <Switch checked={debugGrid} onChange={setDebugGrid} checkedText="网格" uncheckedText="无网格" />
        <Button icon={<IconRefresh />} loading={loading} onClick={loadPreview}>
          生成预览
        </Button>
        <Button icon={<IconPrinter />}>打印校准页</Button>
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
