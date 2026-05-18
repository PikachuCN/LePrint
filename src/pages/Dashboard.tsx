import { Alert, Descriptions, Link, Space, Tag, Typography } from '@arco-design/web-react';

const { Paragraph } = Typography;

export function Dashboard() {
  return (
    <Space direction="vertical" size="large" className="page-stack">
      <Alert
        type="info"
        title="LePrint 便携式 Web 打印组件"
        content="当前版本提供 Tauri + React 桌面壳、本地打印 API、模板管理、打印历史和便携 Data 目录。"
      />
      <Descriptions
        column={1}
        data={[
          { label: '服务地址', value: 'http://127.0.0.1:17888/api/v1' },
          { label: 'Demo 页面', value: 'http://127.0.0.1:17888/demo（后续内置到服务）' },
          { label: '目标产物', value: 'dist/label-print-server.exe' },
          { label: '运行模式', value: <Tag color="green">便携模式</Tag> },
        ]}
      />
      <Paragraph>
        第三方系统后续可通过 <Link href="http://127.0.0.1:17888/api/v1/health">健康检查接口</Link>{' '}
        判断本地服务是否已经启动。
      </Paragraph>
    </Space>
  );
}
