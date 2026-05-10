import {
  Alert,
  Button,
  Descriptions,
  Form,
  Input,
  InputNumber,
  Message,
  Space,
  Switch,
  Tag,
  Typography,
} from '@arco-design/web-react';
import { IconDelete, IconLink, IconRefresh, IconRobot, IconSave } from '@arco-design/web-react/icon';
import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  getAiSettings,
  getUrlSchemeStatus,
  registerUrlScheme,
  saveAiSettings,
  unregisterUrlScheme,
} from '../api/client';
import type { AiSettingsResponse, UrlSchemeStatus } from '../api/types';

const { Paragraph } = Typography;

export function Settings() {
  const [urlSchemeStatus, setUrlSchemeStatus] = useState<UrlSchemeStatus | null>(null);
  const [loadingUrlScheme, setLoadingUrlScheme] = useState(false);
  const [changingUrlScheme, setChangingUrlScheme] = useState(false);
  const [aiSettings, setAiSettings] = useState<AiSettingsResponse | null>(null);
  const [loadingAiSettings, setLoadingAiSettings] = useState(false);
  const [savingAiSettings, setSavingAiSettings] = useState(false);
  const [aiForm, setAiForm] = useState({
    enabled: false,
    baseUrl: 'https://api.openai.com/v1',
    model: 'gpt-4.1-mini',
    apiKey: '',
    timeoutSecs: 30,
  });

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

  const loadAiSettings = useCallback(async () => {
    setLoadingAiSettings(true);
    try {
      const settings = await getAiSettings();
      setAiSettings(settings);
      setAiForm((current) => ({
        ...current,
        enabled: settings.enabled,
        baseUrl: settings.baseUrl,
        model: settings.model,
        apiKey: '',
        timeoutSecs: settings.timeoutSecs,
      }));
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '读取 AI 设置失败');
    } finally {
      setLoadingAiSettings(false);
    }
  }, []);

  useEffect(() => {
    void loadAiSettings();
  }, [loadAiSettings]);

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

  const handleSaveAiSettings = async () => {
    setSavingAiSettings(true);
    try {
      const settings = await saveAiSettings({
        enabled: aiForm.enabled,
        baseUrl: aiForm.baseUrl,
        model: aiForm.model,
        apiKey: aiForm.apiKey.trim() ? aiForm.apiKey.trim() : undefined,
        timeoutSecs: aiForm.timeoutSecs,
      });
      setAiSettings(settings);
      setAiForm((current) => ({ ...current, apiKey: '' }));
      Message.success('AI 设置已保存');
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '保存 AI 设置失败');
    } finally {
      setSavingAiSettings(false);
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
            content="AI provider 默认关闭；未启用或配置不完整时，模板生成会继续使用本地 mock。"
          />
          <Descriptions
            border
            column={1}
            data={[
              {
                label: 'Provider 状态',
                value: aiSettings?.enabled ? <Tag color="green">已启用</Tag> : <Tag color="gray">未启用</Tag>,
              },
              {
                label: 'API Key',
                value: aiSettings?.hasApiKey ? <Tag color="green">已配置</Tag> : <Tag color="orangered">未配置</Tag>,
              },
            ]}
            labelStyle={{ width: 120 }}
          />
          <Form layout="vertical" className="settings-form">
            <Form.Item label="启用 AI Provider">
              <Switch
                checked={aiForm.enabled}
                onChange={(checked) => setAiForm((current) => ({ ...current, enabled: checked }))}
              />
            </Form.Item>
            <Form.Item label="Base URL">
              <Input
                value={aiForm.baseUrl}
                placeholder="https://api.openai.com/v1"
                onChange={(value) => setAiForm((current) => ({ ...current, baseUrl: value }))}
              />
            </Form.Item>
            <Form.Item label="模型">
              <Input
                value={aiForm.model}
                placeholder="gpt-4.1-mini"
                onChange={(value) => setAiForm((current) => ({ ...current, model: value }))}
              />
            </Form.Item>
            <Form.Item label="API Key">
              <Input.Password
                value={aiForm.apiKey}
                placeholder={aiSettings?.hasApiKey ? '留空表示沿用已保存密钥' : '请输入 API Key'}
                onChange={(value) => setAiForm((current) => ({ ...current, apiKey: value }))}
              />
            </Form.Item>
            <Form.Item label="超时秒数">
              <InputNumber
                min={5}
                max={180}
                value={aiForm.timeoutSecs}
                onChange={(value) =>
                  setAiForm((current) => ({ ...current, timeoutSecs: Number(value) || 30 }))
                }
              />
            </Form.Item>
            <Space wrap>
              <Button
                type="primary"
                icon={<IconSave />}
                loading={savingAiSettings}
                onClick={handleSaveAiSettings}
              >
                保存 AI 设置
              </Button>
              <Button icon={<IconRobot />} loading={loadingAiSettings} onClick={() => void loadAiSettings()}>
                刷新 AI 设置
              </Button>
            </Space>
          </Form>
        </Space>
      </div>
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
