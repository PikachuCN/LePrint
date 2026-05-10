import { Form, Input, Switch, Typography } from '@arco-design/web-react';

const { Paragraph } = Typography;

export function Settings() {
  return (
    <>
      <Paragraph>设置页将管理 Token、HTTPS、开机启动和 URL Scheme 注册。</Paragraph>
      <Form layout="vertical" className="settings-form">
        <Form.Item label="HTTP 地址">
          <Input value="127.0.0.1:17888" readOnly />
        </Form.Item>
        <Form.Item label="局域网访问">
          <Switch checked={false} disabled />
        </Form.Item>
        <Form.Item label="URL Scheme">
          <Input value="labelprint://open" readOnly />
        </Form.Item>
      </Form>
    </>
  );
}
