import { Button, Empty, Message, Space, Table, Tag, Typography } from '@arco-design/web-react';
import { IconEdit, IconRefresh, IconSettings } from '@arco-design/web-react/icon';
import { useEffect, useState } from 'react';
import { getPrinters, openPrinterPreferences, openPrinterProperties } from '../api/client';
import type { PrinterInfo } from '../api/types';

const { Paragraph } = Typography;

const statusColor: Record<PrinterInfo['status'], string> = {
  ready: 'green',
  paused: 'orange',
  printing: 'blue',
  offline: 'red',
  error: 'red',
  unknown: 'gray',
};

const statusText: Record<PrinterInfo['status'], string> = {
  ready: '就绪',
  paused: '暂停',
  printing: '打印中',
  offline: '离线',
  error: '错误',
  unknown: '未知',
};

export function PrinterList() {
  const [items, setItems] = useState<PrinterInfo[]>([]);
  const [loading, setLoading] = useState(false);
  const [openingKey, setOpeningKey] = useState('');

  async function loadPrinters() {
    setLoading(true);
    try {
      const response = await getPrinters();
      setItems(response.items);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取打印机失败');
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadPrinters();
  }, []);

  async function openPreferences(printerName: string) {
    setOpeningKey(`${printerName}:preferences`);
    try {
      await openPrinterPreferences(printerName);
      Message.success('已打开打印首选项');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '打开打印首选项失败');
    } finally {
      setOpeningKey('');
    }
  }

  async function openProperties(printerName: string) {
    setOpeningKey(`${printerName}:properties`);
    try {
      await openPrinterProperties(printerName);
      Message.success('已打开打印机属性');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '打开打印机属性失败');
    } finally {
      setOpeningKey('');
    }
  }

  return (
    <Space direction="vertical" className="page-stack">
      <Space>
        <Button icon={<IconRefresh />} loading={loading} onClick={loadPrinters}>
          刷新打印机
        </Button>
      </Space>
      <Paragraph>当前通过 Windows Winspool 读取本机打印机，纸张和 DPI 能力会在后续继续细化。</Paragraph>
      <Table
        rowKey="name"
        loading={loading}
        pagination={false}
        noDataElement={<Empty description="未发现打印机" />}
        data={items}
        columns={[
          {
            title: '打印机',
            dataIndex: 'name',
            render: (name, record) => (
              <Space>
                <span>{name}</span>
                {record.isDefault ? <Tag color="arcoblue">默认</Tag> : null}
              </Space>
            ),
          },
          { title: '驱动', dataIndex: 'driverName' },
          { title: '端口', dataIndex: 'portName' },
          {
            title: '状态',
            dataIndex: 'status',
            render: (status: PrinterInfo['status']) => (
              <Tag color={statusColor[status]}>{statusText[status]}</Tag>
            ),
          },
          {
            title: '操作',
            render: (_, record) => (
              <Space wrap>
                <Button
                  size="mini"
                  icon={<IconSettings />}
                  loading={openingKey === `${record.name}:preferences`}
                  onClick={() => void openPreferences(record.name)}
                >
                  打印首选项
                </Button>
                <Button
                  size="mini"
                  icon={<IconEdit />}
                  loading={openingKey === `${record.name}:properties`}
                  onClick={() => void openProperties(record.name)}
                >
                  打印机属性
                </Button>
              </Space>
            ),
          },
        ]}
      />
    </Space>
  );
}
