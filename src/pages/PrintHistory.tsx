import { Button, Empty, Message, Popconfirm, Space, Table, Tag, Typography } from '@arco-design/web-react';
import { IconDelete, IconPrinter, IconRefresh } from '@arco-design/web-react/icon';
import { useEffect, useState } from 'react';
import { clearPrintHistory, deletePrintHistory, getPrintHistory, reprintHistory } from '../api/client';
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
  const [reprintingId, setReprintingId] = useState<number | null>(null);
  const [deletingId, setDeletingId] = useState<number | null>(null);
  const [clearing, setClearing] = useState(false);
  const [batchDeleting, setBatchDeleting] = useState(false);
  const [selectedHistoryIds, setSelectedHistoryIds] = useState<number[]>([]);

  async function loadHistory() {
    setLoading(true);
    try {
      const response = await getPrintHistory();
      setItems(response.items);
      setSelectedHistoryIds((current) =>
        current.filter((historyId) => response.items.some((item) => item.id === historyId)),
      );
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取打印历史失败');
    } finally {
      setLoading(false);
    }
  }

  async function handleReprint(historyId: number) {
    setReprintingId(historyId);
    try {
      const response = await reprintHistory(historyId);
      Message.success(`已重新加入打印队列：${response.jobId}`);
      await loadHistory();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '重打任务失败');
    } finally {
      setReprintingId(null);
    }
  }

  async function handleDeleteHistory(historyId: number) {
    setDeletingId(historyId);
    try {
      await deletePrintHistory(historyId);
      Message.success('打印历史已删除');
      await loadHistory();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '删除打印历史失败');
    } finally {
      setDeletingId(null);
    }
  }

  async function handleDeleteSelected() {
    if (selectedHistoryIds.length === 0) {
      Message.warning('请先选择要删除的历史记录');
      return;
    }

    setBatchDeleting(true);
    try {
      await Promise.all(selectedHistoryIds.map((historyId) => deletePrintHistory(historyId)));
      Message.success(`已删除 ${selectedHistoryIds.length} 条打印历史`);
      setSelectedHistoryIds([]);
      await loadHistory();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '批量删除打印历史失败');
    } finally {
      setBatchDeleting(false);
    }
  }

  async function handleClearHistory() {
    setClearing(true);
    try {
      const response = await clearPrintHistory();
      Message.success(`已清空 ${response.deleted} 条打印历史`);
      setSelectedHistoryIds([]);
      await loadHistory();
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '清空打印历史失败');
    } finally {
      setClearing(false);
    }
  }

  useEffect(() => {
    void loadHistory();
  }, []);

  return (
    <Space direction="vertical" className="page-stack">
      <Space wrap>
        <Button icon={<IconRefresh />} loading={loading} onClick={loadHistory}>
          刷新历史
        </Button>
        <Popconfirm
          title={`确认删除已选择的 ${selectedHistoryIds.length} 条打印历史？`}
          content="删除后不会影响已完成的打印结果，但无法从这些历史记录重打。"
          okText="删除"
          cancelText="取消"
          onOk={handleDeleteSelected}
        >
          <Button
            icon={<IconDelete />}
            status="danger"
            disabled={selectedHistoryIds.length === 0}
            loading={batchDeleting}
          >
            删除所选
          </Button>
        </Popconfirm>
        <Popconfirm
          title="确认清空全部打印历史？"
          content="清空后历史列表不可恢复，当前打印队列不受影响。"
          okText="清空"
          cancelText="取消"
          onOk={handleClearHistory}
        >
          <Button
            icon={<IconDelete />}
            status="danger"
            disabled={items.length === 0}
            loading={clearing}
          >
            清空历史
          </Button>
        </Popconfirm>
      </Space>
      <Paragraph>
        当前展示 SQLite 中的打印历史记录，可基于历史请求重新加入打印队列，也可以清理不再需要的记录。
      </Paragraph>
      <Table
        rowKey="id"
        loading={loading}
        pagination={false}
        noDataElement={<Empty description="暂无打印历史" />}
        data={items}
        rowSelection={{
          type: 'checkbox',
          selectedRowKeys: selectedHistoryIds,
          onChange: (keys) => setSelectedHistoryIds(keys.map(Number)),
        }}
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
          {
            title: '操作',
            render: (_, record) => (
              <Space wrap>
                <Button
                  size="mini"
                  icon={<IconPrinter />}
                  loading={reprintingId === record.id}
                  onClick={() => void handleReprint(record.id)}
                >
                  重打
                </Button>
                <Popconfirm
                  title="确认删除这条打印历史？"
                  content="删除后无法再从这条记录重打。"
                  okText="删除"
                  cancelText="取消"
                  onOk={() => handleDeleteHistory(record.id)}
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
    </Space>
  );
}
