import { Button, Empty, Message, Space, Table, Tag, Typography } from '@arco-design/web-react';
import { IconDownload, IconRefresh, IconUpload } from '@arco-design/web-react/icon';
import type { ChangeEvent } from 'react';
import { useEffect, useRef, useState } from 'react';
import { exportTemplate, exportTemplates, getTemplates, importTemplates } from '../api/client';
import type { LabelTemplate } from '../api/types';

const { Paragraph } = Typography;

export function TemplateList() {
  const [items, setItems] = useState<LabelTemplate[]>([]);
  const [loading, setLoading] = useState(false);
  const [importing, setImporting] = useState(false);
  const [exporting, setExporting] = useState(false);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  async function loadTemplates() {
    setLoading(true);
    try {
      const response = await getTemplates();
      setItems(response.items);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取模板失败');
    } finally {
      setLoading(false);
    }
  }

  async function handleImportFile(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) {
      return;
    }

    setImporting(true);
    try {
      const content = await file.text();
      const payload = JSON.parse(content) as unknown;
      const templates = extractTemplates(payload);
      const response = await importTemplates(templates, true);
      Message.success(
        `导入完成：成功 ${response.imported} 个，跳过 ${response.skipped} 个，失败 ${response.failed} 个`,
      );
      await loadTemplates();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '导入模板失败');
    } finally {
      setImporting(false);
    }
  }

  async function handleExportAll() {
    setExporting(true);
    try {
      const response = await exportTemplates();
      downloadJson(response, 'label-print-templates.json');
      Message.success('模板已导出');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '导出模板失败');
    } finally {
      setExporting(false);
    }
  }

  async function handleExportOne(templateId: string) {
    setExporting(true);
    try {
      const response = await exportTemplate(templateId);
      downloadJson(response, `label-template-${templateId}.json`);
      Message.success('模板已导出');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '导出模板失败');
    } finally {
      setExporting(false);
    }
  }

  useEffect(() => {
    void loadTemplates();
  }, []);

  return (
    <Space direction="vertical" className="page-stack">
      <Space>
        <Button icon={<IconRefresh />} loading={loading} onClick={loadTemplates}>
          刷新模板
        </Button>
        <Button
          icon={<IconUpload />}
          loading={importing}
          onClick={() => fileInputRef.current?.click()}
        >
          导入模板
        </Button>
        <Button
          icon={<IconDownload />}
          loading={exporting}
          disabled={items.length === 0}
          onClick={handleExportAll}
        >
          导出全部
        </Button>
      </Space>
      <input
        ref={fileInputRef}
        type="file"
        accept="application/json,.json"
        className="hidden-file-input"
        onChange={handleImportFile}
      />
      <Paragraph>模板存储已接入 SQLite，首次启动会自动写入固定资产标签示例模板。</Paragraph>
      <Table
        rowKey="id"
        loading={loading}
        pagination={false}
        noDataElement={<Empty description="暂无模板" />}
        data={items}
        columns={[
          { title: '模板名称', dataIndex: 'name' },
          { title: '模板 ID', dataIndex: 'id' },
          {
            title: '模式',
            dataIndex: 'mode',
            render: (mode: LabelTemplate['mode']) => (
              <Tag color={mode === 'structured' ? 'green' : 'arcoblue'}>
                {mode === 'structured' ? '结构化' : 'HTML'}
              </Tag>
            ),
          },
          {
            title: '尺寸',
            render: (_, record) => `${record.size.widthMm}mm x ${record.size.heightMm}mm`,
          },
          {
            title: 'DPI',
            render: (_, record) => record.size.dpi,
          },
          {
            title: '组件数',
            render: (_, record) => record.components.length,
          },
          { title: '更新时间', dataIndex: 'updatedAt' },
          {
            title: '操作',
            render: (_, record) => (
              <Button
                size="mini"
                icon={<IconDownload />}
                loading={exporting}
                onClick={() => void handleExportOne(record.id)}
              >
                导出
              </Button>
            ),
          },
        ]}
      />
    </Space>
  );
}

function extractTemplates(payload: unknown): LabelTemplate[] {
  if (Array.isArray(payload)) {
    return payload as LabelTemplate[];
  }
  if (isRecord(payload) && Array.isArray(payload.templates)) {
    return payload.templates as LabelTemplate[];
  }
  if (isRecord(payload) && typeof payload.id === 'string') {
    return [payload as unknown as LabelTemplate];
  }

  throw new Error('导入文件必须是模板对象、模板数组或包含 templates 的模板包');
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

function downloadJson(payload: unknown, fileName: string) {
  const blob = new Blob([JSON.stringify(payload, null, 2)], {
    type: 'application/json;charset=utf-8',
  });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = sanitizeFileName(fileName);
  link.click();
  URL.revokeObjectURL(url);
}

function sanitizeFileName(fileName: string) {
  return fileName.replace(/[\\/:*?"<>|]/g, '_');
}
