use serde::{Deserialize, Serialize};

// 模板结构会与前端 TypeScript 类型保持同构，后续再补充完整组件枚举。
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelTemplate {
    pub id: String,
    pub name: String,
    pub mode: TemplateMode,
    pub version: u32,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TemplateMode {
    Structured,
    Html,
}
