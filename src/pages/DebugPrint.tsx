import { Button, Space, Typography } from '@arco-design/web-react';
import { IconPrinter, IconSave } from '@arco-design/web-react/icon';

const { Paragraph } = Typography;

export function DebugPrint() {
  return (
    <Space direction="vertical" className="page-stack">
      <Paragraph>调试页将提供 1mm/5mm 网格、可打印区域、校准页和最终 PNG 导出。</Paragraph>
      <Space>
        <Button icon={<IconPrinter />}>打印校准页</Button>
        <Button icon={<IconSave />}>导出预览 PNG</Button>
      </Space>
    </Space>
  );
}
