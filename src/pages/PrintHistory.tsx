import { Button, Empty, Message, Space, Table, Tag, Typography } from '@arco-design/web-react';
import { IconRefresh } from '@arco-design/web-react/icon';
import { useEffect, useState } from 'react';
import { getPrintHistory } from '../api/client';
import type { PrintHistoryItem, PrintJobStatus } from '../api/types';

const { Paragraph } = Typography;

const statusColor: Record<PrintJobStatus, string> = {
  queued: 'gray',
  rendering: 'arcoblue',
  spooling: 'arcoblue',
  printing: 'blue',
  completed: 'green',
  failed: 'red',
  cancelled: 'orange',
};

const statusText: Record<PrintJobStatus, string> = {
  queued: '排队中',
  rendering: '渲染中',
  spooling: '写入队列',
  printing: '打印中',
  completed: '已完成',
  failed: '失败',
  cancelled: '已取消',
};

export function PrintHistory() {
  const [items, setItems] = useState<PrintHistoryItem[]>([]);
  const [loading, setLoading] = useState(false);

  async function loadHistory() {
    setLoading(true);
    try {
      const response = await getPrintHistory();
      setItems(response.items);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取打印历史失败');
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadHistory();
  }, []);

  return (
    <Space direction="vertical" className="page-stack">
      <Space>
        <Button icon={<IconRefresh />} loading={loading} onClick={loadHistory}>
          刷新历史
        </Button>
      </Space>
      <Paragraph>当前展示 SQLite 中的打印历史记录；队列进度和重打会在后续继续补齐。</Paragraph>
      <Table
        rowKey="id"
        loading={loading}
        pagination={false}
        noDataElement={<Empty description="暂无打印历史" />}
        data={items}
        columns={[
          { title: '任务 ID', dataIndex: 'jobId' },
          { title: '打印机', dataIndex: 'printerName' },
          { title: '模板', dataIndex: 'templateId', render: (value) => value || '直接 HTML' },
          {
            title: '状态',
            dataIndex: 'status',
            render: (status: PrintJobStatus) => (
              <Tag color={statusColor[status]}>{statusText[status]}</Tag>
            ),
          },
          { title: '创建时间', dataIndex: 'createdAt' },
        ]}
      />
    </Space>
  );
}
