import { Card, Grid, Space, Typography } from '@arco-design/web-react';

const { Title, Paragraph } = Typography;

export function TemplateEditor() {
  return (
    <Grid.Row gutter={16}>
      <Grid.Col span={6}>
        <Card title="组件面板">
          <Paragraph>文本、二维码、条形码等组件将在模板编辑器里程碑补齐。</Paragraph>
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
