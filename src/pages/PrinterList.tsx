import { Empty, Space, Typography } from '@arco-design/web-react';

const { Paragraph } = Typography;

export function PrinterList() {
  return (
    <Space direction="vertical" className="page-stack">
      <Paragraph>打印机枚举将在后续里程碑接入 Windows Winspool 与 GDI 能力。</Paragraph>
      <Empty description="尚未读取打印机" />
    </Space>
  );
}
