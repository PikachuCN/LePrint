import { Button, Empty, Space, Typography } from '@arco-design/web-react';
import { IconDownload, IconUpload } from '@arco-design/web-react/icon';

const { Paragraph } = Typography;

export function TemplateList() {
  return (
    <Space direction="vertical" className="page-stack">
      <Space>
        <Button icon={<IconUpload />}>导入模板</Button>
        <Button icon={<IconDownload />}>导出模板</Button>
      </Space>
      <Paragraph>第一版内置固定资产标签模板，模板 CRUD 会在模板里程碑实现。</Paragraph>
      <Empty description="模板存储尚未初始化" />
    </Space>
  );
}
