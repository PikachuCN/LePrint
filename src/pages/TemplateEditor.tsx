import { Button, Card, Grid, Message, Space, Typography } from '@arco-design/web-react';
import { IconRobot } from '@arco-design/web-react/icon';
import { useState } from 'react';
import { generateTemplate, saveTemplate } from '../api/client';

const { Title, Paragraph } = Typography;

export function TemplateEditor() {
  const [loading, setLoading] = useState(false);

  async function generateAssetTemplate() {
    setLoading(true);
    try {
      const response = await generateTemplate({
        scenario: '固定资产标签',
        labelSize: { widthMm: 50, heightMm: 30 },
        fields: [
          { name: 'assetCode', label: '资产编号', type: 'string' },
          { name: 'assetName', label: '资产名称', type: 'string' },
          { name: 'department', label: '部门', type: 'string' },
        ],
        requirements: '包含二维码，资产编号加粗，整体简洁',
      });
      await saveTemplate(response.template);
      Message.success(`已生成并保存模板：${response.template.name}`);
    } catch (error) {
      Message.error(error instanceof Error ? error.message : '生成模板失败');
    } finally {
      setLoading(false);
    }
  }

  return (
    <Grid.Row gutter={16}>
      <Grid.Col span={6}>
        <Card title="组件面板">
          <Space direction="vertical">
            <Paragraph>文本、二维码、条形码等组件将在模板编辑器里程碑补齐。</Paragraph>
            <Button icon={<IconRobot />} loading={loading} onClick={generateAssetTemplate}>
              AI 生成固定资产模板
            </Button>
          </Space>
        </Card>
      </Grid.Col>
      <Grid.Col span={12}>
        <Card title="标签画布">
          <div className="editor-canvas-placeholder">
            <Title heading={6}>50mm x 30mm</Title>
            <Paragraph>画布、网格、拖拽和磁力对齐将在后续实现。</Paragraph>
          </div>
        </Card>
      </Grid.Col>
      <Grid.Col span={6}>
        <Card title="属性面板">
          <Space direction="vertical">
            <Paragraph>选中组件后在此编辑尺寸、样式和绑定字段。</Paragraph>
          </Space>
        </Card>
      </Grid.Col>
    </Grid.Row>
  );
}
