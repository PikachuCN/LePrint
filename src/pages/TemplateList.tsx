import {
  Button,
  Empty,
  Form,
  Grid,
  Input,
  InputNumber,
  Message,
  Modal,
  Popconfirm,
  Select,
  Space,
  Table,
  Tag,
  Typography,
} from '@arco-design/web-react';
import {
  IconCopy,
  IconDelete,
  IconDownload,
  IconEdit,
  IconPlus,
  IconRefresh,
  IconUpload,
} from '@arco-design/web-react/icon';
import type { ChangeEvent } from 'react';
import { useEffect, useRef, useState } from 'react';
import {
  createTemplate,
  deleteTemplate,
  exportTemplate,
  exportTemplates,
  getTemplates,
  importTemplates,
  saveTemplate,
} from '../api/client';
import type { LabelTemplate } from '../api/types';

const { Paragraph } = Typography;

interface TemplateFormValue {
  id: string;
  name: string;
  mode: LabelTemplate['mode'];
  widthMm: number;
  heightMm: number;
  dpi: 203 | 300 | 600;
}

interface RenameFormValue {
  name: string;
}

export function TemplateList() {
  const [items, setItems] = useState<LabelTemplate[]>([]);
  const [loading, setLoading] = useState(false);
  const [importing, setImporting] = useState(false);
  const [exportingId, setExportingId] = useState('');
  const [saving, setSaving] = useState(false);
  const [renaming, setRenaming] = useState(false);
  const [deletingId, setDeletingId] = useState('');
  const [createVisible, setCreateVisible] = useState(false);
  const [renamingTemplate, setRenamingTemplate] = useState<LabelTemplate | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [form] = Form.useForm<TemplateFormValue>();
  const [renameForm] = Form.useForm<RenameFormValue>();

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
    setExportingId('__all__');
    try {
      const response = await exportTemplates();
      downloadJson(response, 'label-print-templates.json');
      Message.success('全部模板已导出');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '导出模板失败');
    } finally {
      setExportingId('');
    }
  }

  async function handleExportOne(templateId: string) {
    setExportingId(templateId);
    try {
      const response = await exportTemplate(templateId);
      downloadJson(response, `label-template-${templateId}.json`);
      Message.success('模板已导出');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '导出模板失败');
    } finally {
      setExportingId('');
    }
  }

  async function handleCreateTemplate() {
    try {
      const value = await form.validate();
      setSaving(true);
      await createTemplate(createBlankTemplate(value));
      Message.success('模板已新建');
      setCreateVisible(false);
      form.resetFields();
      await loadTemplates();
    } catch (error) {
      if (error instanceof Error) {
        Message.error(error.message);
      }
    } finally {
      setSaving(false);
    }
  }

  async function handleCopyTemplate(template: LabelTemplate) {
    setSaving(true);
    try {
      const now = new Date().toISOString();
      const nextId = uniqueTemplateId(`${template.id}-copy`, items);
      await createTemplate({
        ...cloneTemplate(template),
        id: nextId,
        name: `${template.name} 副本`,
        createdAt: now,
        updatedAt: now,
      });
      Message.success('模板副本已创建');
      await loadTemplates();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '复制模板失败');
    } finally {
      setSaving(false);
    }
  }

  async function handleRenameTemplate() {
    if (!renamingTemplate) {
      return;
    }

    try {
      const value = await renameForm.validate();
      setRenaming(true);
      await saveTemplate({
        ...cloneTemplate(renamingTemplate),
        name: value.name.trim(),
        updatedAt: new Date().toISOString(),
      });
      Message.success('模板名称已更新');
      setRenamingTemplate(null);
      await loadTemplates();
    } catch (error) {
      if (error instanceof Error) {
        Message.error(error.message);
      }
    } finally {
      setRenaming(false);
    }
  }

  async function handleDeleteTemplate(templateId: string) {
    setDeletingId(templateId);
    try {
      await deleteTemplate(templateId);
      Message.success('模板已删除');
      await loadTemplates();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '删除模板失败');
    } finally {
      setDeletingId('');
    }
  }

  function openCreateModal() {
    form.setFieldsValue({
      id: `label-${Date.now()}`,
      name: '新标签模板',
      mode: 'structured',
      widthMm: 50,
      heightMm: 30,
      dpi: 203,
    });
    setCreateVisible(true);
  }

  function openRenameModal(template: LabelTemplate) {
    setRenamingTemplate(template);
    renameForm.setFieldsValue({ name: template.name });
  }

  useEffect(() => {
    void loadTemplates();
  }, []);

  return (
    <Space direction="vertical" className="page-stack">
      <Space wrap>
        <Button type="primary" icon={<IconPlus />} onClick={openCreateModal}>
          新建模板
        </Button>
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
          loading={exportingId === '__all__'}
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
            width: 340,
            render: (_, record) => (
              <Space wrap>
                <Button
                  size="mini"
                  icon={<IconEdit />}
                  loading={renaming}
                  onClick={() => openRenameModal(record)}
                >
                  改名
                </Button>
                <Button
                  size="mini"
                  icon={<IconDownload />}
                  loading={exportingId === record.id}
                  onClick={() => void handleExportOne(record.id)}
                >
                  导出
                </Button>
                <Button
                  size="mini"
                  icon={<IconCopy />}
                  loading={saving}
                  onClick={() => void handleCopyTemplate(record)}
                >
                  复制
                </Button>
                <Popconfirm
                  title={`确认删除模板「${record.name}」？`}
                  content="删除后不可恢复，正在使用该模板的打印请求会失败。"
                  okText="删除"
                  cancelText="取消"
                  onOk={() => handleDeleteTemplate(record.id)}
                >
                  <Button
                    size="mini"
                    status="danger"
                    icon={<IconDelete />}
                    loading={deletingId === record.id}
                  >
                    删除
                  </Button>
                </Popconfirm>
              </Space>
            ),
          },
        ]}
      />
      <Modal
        title="新建模板"
        visible={createVisible}
        confirmLoading={saving}
        onCancel={() => setCreateVisible(false)}
        onOk={() => void handleCreateTemplate()}
      >
        <Form form={form} layout="vertical">
          <Form.Item
            field="id"
            label="模板 ID"
            rules={[
              { required: true, message: '请输入模板 ID' },
              {
                validator: (value, callback) => {
                  if (!/^[a-zA-Z0-9_-]+$/.test(String(value ?? ''))) {
                    callback('模板 ID 只能包含字母、数字、下划线和短横线');
                    return;
                  }
                  if (items.some((item) => item.id === value)) {
                    callback('模板 ID 已存在');
                  }
                },
              },
            ]}
          >
            <Input placeholder="asset-50x30" />
          </Form.Item>
          <Form.Item field="name" label="模板名称" rules={[{ required: true, message: '请输入模板名称' }]}>
            <Input placeholder="固定资产标签 50x30" />
          </Form.Item>
          <Form.Item field="mode" label="模板模式" rules={[{ required: true, message: '请选择模板模式' }]}>
            <Select>
              <Select.Option value="structured">结构化组件模板</Select.Option>
              <Select.Option value="html">HTML 模板</Select.Option>
            </Select>
          </Form.Item>
          <Grid.Row gutter={12}>
            <Grid.Col span={8}>
              <Form.Item field="widthMm" label="宽度 mm" rules={[{ required: true, message: '请输入宽度' }]}>
                <InputNumber min={10} precision={2} />
              </Form.Item>
            </Grid.Col>
            <Grid.Col span={8}>
              <Form.Item field="heightMm" label="高度 mm" rules={[{ required: true, message: '请输入高度' }]}>
                <InputNumber min={10} precision={2} />
              </Form.Item>
            </Grid.Col>
            <Grid.Col span={8}>
              <Form.Item field="dpi" label="DPI" rules={[{ required: true, message: '请选择 DPI' }]}>
                <Select>
                  <Select.Option value={203}>203</Select.Option>
                  <Select.Option value={300}>300</Select.Option>
                  <Select.Option value={600}>600</Select.Option>
                </Select>
              </Form.Item>
            </Grid.Col>
          </Grid.Row>
        </Form>
      </Modal>
      <Modal
        title="编辑模板名称"
        visible={Boolean(renamingTemplate)}
        confirmLoading={renaming}
        onCancel={() => setRenamingTemplate(null)}
        onOk={() => void handleRenameTemplate()}
      >
        <Form form={renameForm} layout="vertical">
          <Form.Item
            field="name"
            label="模板名称"
            rules={[
              { required: true, message: '请输入模板名称' },
              {
                validator: (value, callback) => {
                  if (!String(value ?? '').trim()) {
                    callback('模板名称不能为空');
                  }
                },
              },
            ]}
          >
            <Input placeholder="固定资产标签 50x30" />
          </Form.Item>
        </Form>
      </Modal>
    </Space>
  );
}

function createBlankTemplate(value: TemplateFormValue): LabelTemplate {
  const now = new Date().toISOString();
  const mode = value.mode ?? 'structured';
  return {
    id: value.id.trim(),
    name: value.name.trim(),
    mode,
    version: 1,
    size: {
      widthMm: Number(value.widthMm),
      heightMm: Number(value.heightMm),
      dpi: value.dpi,
    },
    layout: {
      rotation: 0,
      mirrorX: false,
      mirrorY: false,
    },
    params: [],
    components: [],
    html: mode === 'html'
      ? {
          content: '<div class="label">\n  <div class="title">{{title}}</div>\n  <div class="line">{{description}}</div>\n</div>',
          css: '.label{width:100%;height:100%;padding:4mm;font-family:"Microsoft YaHei",Arial,sans-serif;}\n.title{font-size:14pt;font-weight:700;}\n.line{margin-top:2mm;font-size:9pt;}',
        }
      : undefined,
    testData: [
      mode === 'html'
        ? { title: '测试标题', description: '这里是模板调试说明' }
        : { assetCode: 'FA-2026-0001', assetName: 'ThinkPad X1', department: 'IT 部门' },
    ],
    createdAt: now,
    updatedAt: now,
  };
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

function cloneTemplate(template: LabelTemplate): LabelTemplate {
  return JSON.parse(JSON.stringify(template)) as LabelTemplate;
}

function uniqueTemplateId(baseId: string, templates: LabelTemplate[]) {
  let candidate = sanitizeTemplateId(baseId);
  let index = 2;
  while (templates.some((template) => template.id === candidate)) {
    candidate = `${sanitizeTemplateId(baseId)}-${index}`;
    index += 1;
  }
  return candidate;
}

function sanitizeTemplateId(value: string) {
  return value.replace(/[^a-zA-Z0-9_-]/g, '-').replace(/-+/g, '-').replace(/^-|-$/g, '') || `label-${Date.now()}`;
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
