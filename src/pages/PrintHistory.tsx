import { Empty, Typography } from '@arco-design/web-react';

const { Paragraph } = Typography;

export function PrintHistory() {
  return (
    <>
      <Paragraph>打印历史将在 SQLite 存储和打印任务队列完成后展示。</Paragraph>
      <Empty description="暂无打印历史" />
    </>
  );
}
