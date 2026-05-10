import { Button, Empty, Message, Space, Table, Tag, Typography } from '@arco-design/web-react';
import { IconDownload, IconRefresh, IconUpload } from '@arco-design/web-react/icon';
import { useEffect, useState } from 'react';
import { getTemplates } from '../api/client';
import type { LabelTemplate } from '../api/types';

const { Paragraph } = Typography;

export function TemplateList() {
  const [items, setItems] = useState<LabelTemplate[]>([]);
  const [loading, setLoading] = useState(false);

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

  useEffect(() => {
    void loadTemplates();
  }, []);

  return (
    <Space direction="vertical" className="page-stack">
      <Space>
        <Button icon={<IconRefresh />} loading={loading} onClick={loadTemplates}>
          刷新模板
        </Button>
        <Button icon={<IconUpload />}>导入模板</Button>
        <Button icon={<IconDownload />}>导出模板</Button>
      </Space>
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
        ]}
      />
    </Space>
  );
}
