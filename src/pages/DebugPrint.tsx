import { Button, Image, Message, Space, Switch, Typography } from '@arco-design/web-react';
import { IconPrinter, IconRefresh, IconSave } from '@arco-design/web-react/icon';
import { useState } from 'react';
import { previewTemplate } from '../api/client';

const { Paragraph } = Typography;

export function DebugPrint() {
  const [debugGrid, setDebugGrid] = useState(true);
  const [previewUrl, setPreviewUrl] = useState('');
  const [loading, setLoading] = useState(false);

  async function loadPreview() {
    setLoading(true);
    try {
      const response = await previewTemplate({
        templateId: 'asset-50x30',
        data: {
          assetCode: 'FA-2026-0001',
          assetName: 'ThinkPad X1',
          department: 'IT 部门',
        },
        options: { debugGrid },
      });
      setPreviewUrl(response.dataUrl);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成预览失败');
    } finally {
      setLoading(false);
    }
  }

  return (
    <Space direction="vertical" className="page-stack">
      <Paragraph>当前可生成内置固定资产模板预览 PNG；隐藏 WebView2 捕获会在后续渲染里程碑接入。</Paragraph>
      <Space>
        <Switch checked={debugGrid} onChange={setDebugGrid} checkedText="网格" uncheckedText="无网格" />
        <Button icon={<IconRefresh />} loading={loading} onClick={loadPreview}>
          生成预览
        </Button>
        <Button icon={<IconPrinter />}>打印校准页</Button>
        <Button icon={<IconSave />}>导出预览 PNG</Button>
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
