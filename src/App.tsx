import {
  Badge,
  Card,
  Layout,
  Menu,
  Space,
  Typography,
} from '@arco-design/web-react';
import {
  IconBug,
  IconDashboard,
  IconFile,
  IconPrinter,
  IconRobot,
  IconSettings,
  IconStorage,
  IconThunderbolt,
} from '@arco-design/web-react/icon';
import type { ReactNode } from 'react';
import { useEffect, useMemo, useState } from 'react';
import { getHealth } from './api/client';
import {
  Dashboard,
  BatchPrint,
  DebugPrint,
  PrintHistory,
  PrinterList,
  Settings,
  TemplateEditor,
  TemplateList,
} from './pages';

const { Header, Sider, Content } = Layout;
const { Title, Text } = Typography;

type PageKey =
  | 'dashboard'
  | 'printers'
  | 'templates'
  | 'editor'
  | 'batch'
  | 'history'
  | 'settings'
  | 'debug';

const pageTitles: Record<PageKey, string> = {
  dashboard: '服务总览',
  printers: '打印机',
  templates: '模板',
  editor: '模板编辑器',
  batch: '批量打印',
  history: '打印历史',
  settings: '设置',
  debug: '打印调试',
};

const pageMap: Record<PageKey, ReactNode> = {
  dashboard: <Dashboard />,
  printers: <PrinterList />,
  templates: <TemplateList />,
  editor: <TemplateEditor />,
  batch: <BatchPrint />,
  history: <PrintHistory />,
  settings: <Settings />,
  debug: <DebugPrint />,
};

type ServiceStatus = 'initializing' | 'running' | 'offline';

function App() {
  const [activePage, setActivePage] = useState<PageKey>('dashboard');
  const [serviceStatus, setServiceStatus] = useState<ServiceStatus>('initializing');

  const menuItems = useMemo(
    () => [
      { key: 'dashboard', label: '服务总览', icon: <IconDashboard /> },
      { key: 'printers', label: '打印机', icon: <IconPrinter /> },
      { key: 'templates', label: '模板', icon: <IconFile /> },
      { key: 'editor', label: '编辑器', icon: <IconRobot /> },
      { key: 'batch', label: '批量打印', icon: <IconThunderbolt /> },
      { key: 'history', label: '打印历史', icon: <IconStorage /> },
      { key: 'settings', label: '设置', icon: <IconSettings /> },
      { key: 'debug', label: '调试校准', icon: <IconBug /> },
    ],
    [],
  );

  useEffect(() => {
    let cancelled = false;
    let timer: number | undefined;

    async function refreshHealth() {
      try {
        await getHealth();
        if (!cancelled) {
          setServiceStatus('running');
        }
      } catch {
        if (!cancelled) {
          setServiceStatus('offline');
        }
      } finally {
        if (!cancelled) {
          timer = window.setTimeout(refreshHealth, 5000);
        }
      }
    }

    void refreshHealth();
    return () => {
      cancelled = true;
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, []);

  const serviceBadge = useMemo(() => {
    if (serviceStatus === 'running') {
      return { status: 'success' as const, text: '服务运行中' };
    }
    if (serviceStatus === 'offline') {
      return { status: 'error' as const, text: '服务未连接' };
    }
    return { status: 'processing' as const, text: '服务初始化中' };
  }, [serviceStatus]);

  return (
    <Layout className="app-shell">
      <Sider className="app-sidebar" width={224}>
        <div className="app-brand">
          <div className="app-brand-mark">LP</div>
          <div>
            <Text className="app-brand-title">LePrint</Text>
            <Text className="app-brand-subtitle">功能强大的Web打印组件</Text>
          </div>
        </div>
        <Menu
          selectedKeys={[activePage]}
          onClickMenuItem={(key) => setActivePage(key as PageKey)}
          className="app-menu"
        >
          {menuItems.map((item) => (
            <Menu.Item key={item.key}>
              <Space>
                {item.icon}
                {item.label}
              </Space>
            </Menu.Item>
          ))}
        </Menu>
      </Sider>
      <Layout>
        <Header className="app-header">
          <div>
            <Title heading={5}>{pageTitles[activePage]}</Title>
            <Text type="secondary">默认监听 127.0.0.1:17888，面向第三方系统提供本地打印 API。</Text>
          </div>
          <Badge status={serviceBadge.status} text={serviceBadge.text} />
        </Header>
        <Content className="app-content">
          <Card className="page-card" bordered={false}>
            {pageMap[activePage]}
          </Card>
        </Content>
      </Layout>
    </Layout>
  );
}

export default App;
