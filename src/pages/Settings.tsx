import {
  Alert,
  Button,
  Descriptions,
  Form,
  Input,
  Message,
  Space,
  Switch,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconDelete, IconLink, IconRefresh } from '@arco-design/web-react/icon';
import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  getUrlSchemeStatus,
  registerUrlScheme,
  unregisterUrlScheme,
} from '../api/client';
import type { UrlSchemeStatus } from '../api/types';

const { Paragraph } = Typography;

export function Settings() {
  const [urlSchemeStatus, setUrlSchemeStatus] = useState<UrlSchemeStatus | null>(null);
  const [loadingUrlScheme, setLoadingUrlScheme] = useState(false);
  const [changingUrlScheme, setChangingUrlScheme] = useState(false);

  const loadUrlSchemeStatus = useCallback(async () => {
    setLoadingUrlScheme(true);
    try {
      const status = await getUrlSchemeStatus();
      setUrlSchemeStatus(status);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取 URL Scheme 状态失败');
    } finally {
      setLoadingUrlScheme(false);
    }
  }, []);

  useEffect(() => {
    void loadUrlSchemeStatus();
  }, [loadUrlSchemeStatus]);

  const urlSchemeTag = useMemo(() => {
    if (!urlSchemeStatus) {
      return <Tag color="gray">读取中</Tag>;
    }
    if (!urlSchemeStatus.supported) {
      return <Tag color="gray">当前平台不支持</Tag>;
    }
    if (!urlSchemeStatus.registered) {
      return <Tag color="orangered">未注册</Tag>;
    }
    if (!urlSchemeStatus.commandMatchesCurrentExecutable) {
      return <Tag color="orange">已注册到其他程序</Tag>;
    }
    return <Tag color="green">已注册</Tag>;
  }, [urlSchemeStatus]);

  const handleRegister = async () => {
    setChangingUrlScheme(true);
    try {
      const status = await registerUrlScheme();
      setUrlSchemeStatus(status);
      Message.success('URL Scheme 已注册');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '注册 URL Scheme 失败');
    } finally {
      setChangingUrlScheme(false);
    }
  };

  const handleUnregister = async () => {
    setChangingUrlScheme(true);
    try {
      const status = await unregisterUrlScheme();
      setUrlSchemeStatus(status);
      Message.success('URL Scheme 已注销');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '注销 URL Scheme 失败');
    } finally {
      setChangingUrlScheme(false);
    }
  };

  const descriptionData = [
    {
      label: '当前状态',
      value: urlSchemeTag,
    },
    {
      label: '启动链接',
      value: urlSchemeStatus?.deepLink ?? 'labelprint://open',
    },
    {
      label: '当前程序',
      value: urlSchemeStatus?.executablePath ?? '读取中',
    },
    {
      label: '已注册命令',
      value: urlSchemeStatus?.command ?? '未注册',
    },
  ];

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
      <div className="settings-section">
        <Space direction="vertical" size="medium" className="page-stack">
          <Alert
            type="info"
            content="URL Scheme 注册写入当前用户 HKCU 注册表，用于第三方网页通过 labelprint://open 拉起本程序。"
          />
          <Descriptions
            border
            column={1}
            data={descriptionData}
            labelStyle={{ width: 120 }}
          />
          <Space wrap>
            <Button
              type="primary"
              icon={<IconLink />}
              loading={changingUrlScheme}
              disabled={urlSchemeStatus?.supported === false}
              onClick={handleRegister}
            >
              注册 URL Scheme
            </Button>
            <Button
              status="danger"
              icon={<IconDelete />}
              loading={changingUrlScheme}
              disabled={urlSchemeStatus?.supported === false}
              onClick={handleUnregister}
            >
              注销 URL Scheme
            </Button>
            <Button
              icon={<IconRefresh />}
              loading={loadingUrlScheme}
              onClick={() => void loadUrlSchemeStatus()}
            >
              刷新状态
            </Button>
          </Space>
        </Space>
      </div>
    </>
  );
}
