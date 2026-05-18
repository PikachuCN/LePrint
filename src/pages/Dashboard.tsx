import {
  Alert,
  Button,
  Card,
  Descriptions,
  Empty,
  Grid,
  Message,
  Progress,
  Space,
  Statistic,
  Table,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconRefresh } from '@arco-design/web-react/icon';
import { useEffect, useMemo, useState } from 'react';
import { getServiceOverview } from '../api/client';
import type {
  PrinterInfo,
  PrinterQueueJob,
  PrinterQueueJobStatus,
  ServiceOverviewResponse,
} from '../api/types';

const { Text } = Typography;

const printerStatusText: Record<PrinterInfo['status'], string> = {
  ready: '就绪',
  paused: '暂停',
  printing: '打印中',
  offline: '离线',
  error: '错误',
  unknown: '未知',
};

const printerStatusColor: Record<PrinterInfo['status'], string> = {
  ready: 'green',
  paused: 'orange',
  printing: 'arcoblue',
  offline: 'red',
  error: 'red',
  unknown: 'gray',
};

const queueStatusText: Record<PrinterQueueJobStatus, string> = {
  queued: '排队中',
  spooling: '写入队列',
  printing: '打印中',
  paused: '已暂停',
  blocked: '已阻塞',
  error: '错误',
  completed: '已完成',
  deleting: '删除中',
  unknown: '未知',
};

const queueStatusColor: Record<PrinterQueueJobStatus, string> = {
  queued: 'gray',
  spooling: 'arcoblue',
  printing: 'blue',
  paused: 'orange',
  blocked: 'red',
  error: 'red',
  completed: 'green',
  deleting: 'gray',
  unknown: 'gray',
};

export function Dashboard() {
  const [overview, setOverview] = useState<ServiceOverviewResponse | null>(null);
  const [loading, setLoading] = useState(false);
  const [errorMessage, setErrorMessage] = useState('');

  async function loadOverview(silent = false) {
    setLoading(true);
    try {
      const response = await getServiceOverview();
      setOverview(response);
      setErrorMessage('');
    } catch (error) {
      const message = error instanceof Error ? error.message : '读取服务总览失败';
      setErrorMessage(message);
      if (!silent) {
        Message.error(message);
      }
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadOverview(true);
    const timer = window.setInterval(() => void loadOverview(true), 8000);
    return () => window.clearInterval(timer);
  }, []);

  const printerRiskText = useMemo(() => {
    if (!overview) {
      return '等待读取';
    }
    if (overview.printers.abnormal.length > 0) {
      return `${overview.printers.abnormal.length} 台异常`;
    }
    if (overview.printers.total === 0) {
      return '未发现';
    }
    return '全部正常';
  }, [overview]);

  if (!overview && errorMessage) {
    return (
      <Space direction="vertical" className="page-stack">
        <Alert type="error" title="服务总览读取失败" content={errorMessage} />
        <Button icon={<IconRefresh />} loading={loading} onClick={() => void loadOverview()}>
          重新读取
        </Button>
      </Space>
    );
  }

  return (
    <Space direction="vertical" size="large" className="page-stack">
      <Space className="dashboard-toolbar" wrap>
        <Button icon={<IconRefresh />} loading={loading} onClick={() => void loadOverview()}>
          刷新总览
        </Button>
        {overview ? (
          <Text type="secondary">最后刷新：{formatDateTime(overview.service.serverTime)}</Text>
        ) : null}
      </Space>

      {errorMessage ? <Alert type="warning" title="总览数据暂未更新" content={errorMessage} /> : null}
      {overview?.printerQueue.readError ? (
        <Alert
          type="warning"
          title="Windows 队列读取不完整"
          content={overview.printerQueue.readError}
        />
      ) : null}
      {overview && overview.printers.abnormal.length > 0 ? (
        <Alert
          type="error"
          title="发现打印机异常"
          content={overview.printers.abnormal.map(printerSummary).join('；')}
        />
      ) : null}

      <Grid.Row gutter={[16, 16]}>
        <Grid.Col xs={24} sm={12} lg={6}>
          <Card>
            <Statistic title="服务端口" value={overview?.service.port ?? 17888} />
            <Text type="secondary">127.0.0.1 本机监听</Text>
          </Card>
        </Grid.Col>
        <Grid.Col xs={24} sm={12} lg={6}>
          <Card>
            <Statistic
              title="今日打印"
              value={overview?.history.todayTotal ?? 0}
              suffix={`成功 ${overview?.history.todayCompleted ?? 0}`}
            />
            <Progress
              percent={Math.round((overview?.history.successRate ?? 0) * 100)}
              size="small"
              status={(overview?.history.todayFailed ?? 0) > 0 ? 'warning' : 'success'}
            />
          </Card>
        </Grid.Col>
        <Grid.Col xs={24} sm={12} lg={6}>
          <Card>
            <Statistic title="打印机状态" value={printerRiskText} />
            <Text type="secondary">
              共 {overview?.printers.total ?? 0} 台，默认 {overview?.printers.defaultPrinter ?? '未设置'}
            </Text>
          </Card>
        </Grid.Col>
        <Grid.Col xs={24} sm={12} lg={6}>
          <Card>
            <Statistic title="Windows 队列" value={overview?.printerQueue.totalJobs ?? 0} />
            <Text type="secondary">
              错误 {overview?.printerQueue.errorJobs ?? 0}，阻塞{' '}
              {overview?.printerQueue.blockedJobs ?? 0}
            </Text>
          </Card>
        </Grid.Col>
      </Grid.Row>

      {overview ? (
        <Grid.Row gutter={[16, 16]}>
          <Grid.Col xs={24} xl={16}>
            <Card title="打印机与队列诊断" className="dashboard-section">
              {overview.printers.abnormal.length === 0 ? (
                <Empty description="当前没有检测到打印机异常" />
              ) : (
                <Table
                  rowKey="name"
                  pagination={false}
                  data={overview.printers.abnormal}
                  columns={[
                    { title: '打印机', dataIndex: 'name' },
                    {
                      title: '状态',
                      dataIndex: 'status',
                      render: (status: PrinterInfo['status']) => (
                        <Tag color={printerStatusColor[status]}>{printerStatusText[status]}</Tag>
                      ),
                    },
                    {
                      title: '原因',
                      dataIndex: 'statusMessages',
                      render: (messages: string[]) => messageTags(messages),
                    },
                    { title: '队列作业', dataIndex: 'queueJobCount' },
                  ]}
                />
              )}
            </Card>
            <Card title="异常与活动作业" className="dashboard-section">
              <Table
                rowKey={(record) => `${record.printerName}-${record.jobId}`}
                pagination={false}
                noDataElement={<Empty description="当前没有需要关注的 Windows 队列作业" />}
                data={overview.printerQueue.jobs}
                columns={[
                  { title: '打印机', dataIndex: 'printerName' },
                  {
                    title: '作业',
                    dataIndex: 'documentName',
                    render: (_, record: PrinterQueueJob) => (
                      <Space direction="vertical" size={2}>
                        <Text>{record.documentName || `Windows 作业 ${record.jobId}`}</Text>
                        {record.leprintJobId ? (
                          <Text type="secondary">{record.leprintJobId}</Text>
                        ) : null}
                      </Space>
                    ),
                  },
                  {
                    title: '状态',
                    dataIndex: 'status',
                    render: (status: PrinterQueueJobStatus) => (
                      <Tag color={queueStatusColor[status]}>{queueStatusText[status]}</Tag>
                    ),
                  },
                  {
                    title: '进度',
                    render: (_, record: PrinterQueueJob) =>
                      record.totalPages > 0
                        ? `${record.pagesPrinted}/${record.totalPages}`
                        : record.pagesPrinted,
                  },
                  {
                    title: '原因',
                    dataIndex: 'statusMessages',
                    render: (messages: string[]) => messageTags(messages),
                  },
                ]}
              />
            </Card>
          </Grid.Col>
          <Grid.Col xs={24} xl={8}>
            <Card title="服务能力" className="dashboard-section">
              <Descriptions
                column={1}
                data={[
                  { label: '版本', value: overview.service.version },
                  { label: 'API 地址', value: overview.service.baseUrl },
                  { label: 'WebView', value: overview.service.webview },
                  { label: '平台', value: overview.service.platform },
                  { label: '启动时间', value: formatDateTime(overview.service.startedAt) },
                  { label: '交付模式', value: overview.service.singleExe ? '单文件便携 exe' : '开发模式' },
                ]}
              />
            </Card>
            <Card title="模板覆盖" className="dashboard-section">
              <Grid.Row gutter={[12, 12]}>
                <Grid.Col span={12}>
                  <Statistic title="模板总数" value={overview.templates.total} />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Statistic title="默认打印设置" value={overview.templates.withPrintSettings} />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Statistic title="结构化" value={overview.templates.structured} />
                </Grid.Col>
                <Grid.Col span={12}>
                  <Statistic title="HTML" value={overview.templates.html} />
                </Grid.Col>
              </Grid.Row>
            </Card>
            <Card title="最近失败" className="dashboard-section">
              {overview.history.recentFailures.length === 0 ? (
                <Empty description="暂无失败记录" />
              ) : (
                <Space direction="vertical" className="page-stack">
                  {overview.history.recentFailures.map((item) => (
                    <div key={item.id} className="dashboard-failure-item">
                      <Space wrap>
                        <Tag color="red">失败</Tag>
                        <Text>{item.printerName}</Text>
                      </Space>
                      <Text type="secondary">{item.templateId || '直接 HTML'} · {item.jobId}</Text>
                    </div>
                  ))}
                </Space>
              )}
            </Card>
          </Grid.Col>
        </Grid.Row>
      ) : (
        <Card>
          <Empty description={loading ? '正在读取服务总览' : '暂无总览数据'} />
        </Card>
      )}
    </Space>
  );
}

function printerSummary(printer: PrinterInfo) {
  const messages = printer.statusMessages.length > 0
    ? printer.statusMessages.join('、')
    : 'Windows 未返回详细原因';
  return `${printer.name}：${messages}`;
}

function messageTags(messages: string[]) {
  if (messages.length === 0) {
    return <Text type="secondary">Windows 未返回详细原因</Text>;
  }
  return (
    <Space wrap>
      {messages.map((message) => (
        <Tag key={message} color={messageColor(message)}>
          {message}
        </Tag>
      ))}
    </Space>
  );
}

function messageColor(message: string) {
  if (message.includes('缺纸') || message.includes('卡纸') || message.includes('错误')) {
    return 'red';
  }
  if (message.includes('暂停') || message.includes('阻塞') || message.includes('用户')) {
    return 'orange';
  }
  return 'gray';
}

function formatDateTime(value: string) {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }
  return date.toLocaleString('zh-CN', { hour12: false });
}
