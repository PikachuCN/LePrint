use axum::Json;
use serde_json::{json, Value};

pub async fn spec() -> Json<Value> {
    Json(openapi_spec())
}

fn openapi_spec() -> Value {
    // 该描述文件随 exe 内置发布，第三方系统可在无外部文档文件时读取接口契约。
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "LePrint 本地标签打印 API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "LePrint 便携式本地 Web 打印组件接口描述。"
        },
        "servers": [
            {
                "url": "http://127.0.0.1:17888/api/v1",
                "description": "默认本机 HTTP 服务"
            }
        ],
        "security": [
            {
                "bearerAuth": []
            }
        ],
        "paths": {
            "/openapi.json": {
                "get": {
                    "tags": ["文档"],
                    "summary": "读取内置 OpenAPI 描述",
                    "security": [],
                    "responses": {
                        "200": {
                            "description": "OpenAPI JSON",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/health": {
                "get": {
                    "tags": ["服务"],
                    "summary": "健康检查",
                    "security": [],
                    "responses": {
                        "200": {
                            "description": "服务可用",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/HealthResponse" },
                                    "examples": {
                                        "default": {
                                            "value": {
                                                "ok": true,
                                                "version": "0.1.0",
                                                "app": "LePrint",
                                                "serverTime": "2026-05-10T12:00:00Z"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/service/info": {
                "get": {
                    "tags": ["服务"],
                    "summary": "读取服务信息",
                    "security": [],
                    "responses": {
                        "200": {
                            "description": "服务信息",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/ServiceInfoResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/service/overview": {
                "get": {
                    "tags": ["服务"],
                    "summary": "读取服务总览与打印机诊断",
                    "description": "聚合服务状态、打印机状态、Windows 队列、今日打印历史和模板覆盖度。打印机错误来自 Windows Winspool 状态位和队列作业状态，具体细节取决于驱动上报能力。",
                    "security": [],
                    "responses": {
                        "200": {
                            "description": "服务总览",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/ServiceOverviewResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/service/url-scheme": {
                "get": {
                    "tags": ["服务"],
                    "summary": "读取 URL Scheme 注册状态",
                    "responses": {
                        "200": {
                            "description": "URL Scheme 状态",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/UrlSchemeStatus" }
                                }
                            }
                        }
                    }
                }
            },
            "/service/url-scheme/register": {
                "post": {
                    "tags": ["服务"],
                    "summary": "注册 labelprint://open",
                    "responses": {
                        "200": {
                            "description": "注册后的状态",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/UrlSchemeStatus" }
                                }
                            }
                        }
                    }
                }
            },
            "/service/url-scheme/unregister": {
                "post": {
                    "tags": ["服务"],
                    "summary": "注销 labelprint://open",
                    "responses": {
                        "200": {
                            "description": "注销后的状态",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/UrlSchemeStatus" }
                                }
                            }
                        }
                    }
                }
            },
            "/printers": {
                "get": {
                    "tags": ["打印机"],
                    "summary": "读取打印机列表",
                    "responses": {
                        "200": {
                            "description": "打印机列表",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/PrinterListResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/printers/{printerName}/capabilities": {
                "get": {
                    "tags": ["打印机"],
                    "summary": "读取打印机能力",
                    "parameters": [
                        { "$ref": "#/components/parameters/PrinterName" }
                    ],
                    "responses": {
                        "200": {
                            "description": "打印机能力",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/PrinterCapabilities" }
                                }
                            }
                        }
                    }
                }
            },
            "/printers/{printerName}/queue/clear": {
                "post": {
                    "tags": ["打印机"],
                    "summary": "清空指定打印机的 Windows 队列",
                    "parameters": [
                        { "$ref": "#/components/parameters/PrinterName" }
                    ],
                    "responses": {
                        "200": {
                            "description": "队列清理结果",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/ClearPrinterQueueResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/printers/{printerName}/preferences/open": {
                "post": {
                    "tags": ["打印机"],
                    "summary": "打开 Windows 打印首选项",
                    "parameters": [
                        { "$ref": "#/components/parameters/PrinterName" }
                    ],
                    "responses": {
                        "200": {
                            "description": "已请求打开打印首选项",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/OpenPrinterDialogResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/printers/{printerName}/properties/open": {
                "post": {
                    "tags": ["打印机"],
                    "summary": "打开 Windows 打印机属性",
                    "parameters": [
                        { "$ref": "#/components/parameters/PrinterName" }
                    ],
                    "responses": {
                        "200": {
                            "description": "已请求打开打印机属性",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/OpenPrinterDialogResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/templates": {
                "get": {
                    "tags": ["模板"],
                    "summary": "读取模板列表",
                    "responses": {
                        "200": {
                            "description": "模板列表",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/TemplateListResponse" }
                                }
                            }
                        }
                    }
                },
                "post": {
                    "tags": ["模板"],
                    "summary": "创建或覆盖模板",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/LabelTemplate" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "保存后的模板",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/LabelTemplate" }
                                }
                            }
                        }
                    }
                }
            },
            "/templates/export": {
                "get": {
                    "tags": ["模板"],
                    "summary": "导出全部模板",
                    "responses": {
                        "200": {
                            "description": "模板导出包",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/TemplateExportResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/templates/import": {
                "post": {
                    "tags": ["模板"],
                    "summary": "导入模板",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "oneOf": [
                                        { "$ref": "#/components/schemas/TemplateImportPackage" },
                                        {
                                            "type": "array",
                                            "items": { "$ref": "#/components/schemas/LabelTemplate" }
                                        },
                                        { "$ref": "#/components/schemas/LabelTemplate" }
                                    ]
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "导入结果",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/TemplateImportResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/templates/preview": {
                "post": {
                    "tags": ["渲染"],
                    "summary": "生成模板预览 PNG",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/PreviewRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "预览图片",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/PreviewResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/templates/render/export": {
                "post": {
                    "tags": ["渲染"],
                    "summary": "导出最终渲染 PNG",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/PreviewRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "导出的 PNG 信息",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/RenderExportResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/templates/{templateId}": {
                "get": {
                    "tags": ["模板"],
                    "summary": "读取单个模板",
                    "parameters": [
                        { "$ref": "#/components/parameters/TemplateId" }
                    ],
                    "responses": {
                        "200": {
                            "description": "模板详情",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/LabelTemplate" }
                                }
                            }
                        }
                    }
                },
                "put": {
                    "tags": ["模板"],
                    "summary": "更新模板",
                    "parameters": [
                        { "$ref": "#/components/parameters/TemplateId" }
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/LabelTemplate" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "更新后的模板",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/LabelTemplate" }
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "tags": ["模板"],
                    "summary": "删除模板",
                    "parameters": [
                        { "$ref": "#/components/parameters/TemplateId" }
                    ],
                    "responses": {
                        "204": {
                            "description": "删除成功"
                        }
                    }
                }
            },
            "/templates/{templateId}/export": {
                "get": {
                    "tags": ["模板"],
                    "summary": "导出单个模板",
                    "parameters": [
                        { "$ref": "#/components/parameters/TemplateId" }
                    ],
                    "responses": {
                        "200": {
                            "description": "模板导出包",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/TemplateExportResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/print/jobs": {
                "post": {
                    "tags": ["打印"],
                    "summary": "创建打印任务",
                    "description": "批量 data 会先渲染为最终纸张位图，再作为一个 Windows GDI 打印文档提交；每条数据和每份副本对应文档中的一页。",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/CreatePrintJobRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "打印任务已入队",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/CreatePrintJobResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/print/jobs/{jobId}": {
                "get": {
                    "tags": ["打印"],
                    "summary": "查询打印任务",
                    "parameters": [
                        { "$ref": "#/components/parameters/JobId" }
                    ],
                    "responses": {
                        "200": {
                            "description": "打印任务状态",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/PrintJobStatusResponse" }
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "tags": ["打印"],
                    "summary": "取消打印任务",
                    "parameters": [
                        { "$ref": "#/components/parameters/JobId" }
                    ],
                    "responses": {
                        "204": {
                            "description": "已请求取消"
                        }
                    }
                }
            },
            "/print/history": {
                "get": {
                    "tags": ["打印"],
                    "summary": "分页读取打印历史",
                    "parameters": [
                        {
                            "name": "page",
                            "in": "query",
                            "schema": { "type": "integer", "minimum": 1, "default": 1 }
                        },
                        {
                            "name": "pageSize",
                            "in": "query",
                            "schema": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "打印历史列表",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/HistoryResponse" }
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "tags": ["打印"],
                    "summary": "清空打印历史",
                    "responses": {
                        "200": {
                            "description": "清空结果",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/ClearHistoryResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/print/history/{historyId}": {
                "delete": {
                    "tags": ["打印"],
                    "summary": "删除单条打印历史",
                    "parameters": [
                        {
                            "name": "historyId",
                            "in": "path",
                            "required": true,
                            "schema": { "type": "integer" }
                        }
                    ],
                    "responses": {
                        "204": {
                            "description": "已删除"
                        }
                    }
                }
            },
            "/print/history/{historyId}/reprint": {
                "post": {
                    "tags": ["打印"],
                    "summary": "基于历史记录重打",
                    "parameters": [
                        {
                            "name": "historyId",
                            "in": "path",
                            "required": true,
                            "schema": { "type": "integer" }
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "新的打印任务",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/CreatePrintJobResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/calibrations": {
                "get": {
                    "tags": ["校准"],
                    "summary": "读取打印机纸张校准参数",
                    "parameters": [
                        { "$ref": "#/components/parameters/CalibrationPrinterName" },
                        { "$ref": "#/components/parameters/PaperKey" },
                        { "$ref": "#/components/parameters/Dpi" }
                    ],
                    "responses": {
                        "200": {
                            "description": "校准参数",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/PrinterCalibration" }
                                }
                            }
                        }
                    }
                },
                "put": {
                    "tags": ["校准"],
                    "summary": "保存打印机纸张校准参数",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/PrinterCalibration" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "保存后的校准参数",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/PrinterCalibration" }
                                }
                            }
                        }
                    }
                }
            },
            "/ai/templates/generate": {
                "post": {
                    "tags": ["AI"],
                    "summary": "根据需求生成标签模板",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/GenerateTemplateRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "生成的模板",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/GenerateTemplateResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/ai/settings": {
                "get": {
                    "tags": ["AI"],
                    "summary": "读取 AI provider 设置",
                    "description": "不会返回 API Key 明文，只返回 hasApiKey。",
                    "responses": {
                        "200": {
                            "description": "AI 设置",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/AiSettingsResponse" }
                                }
                            }
                        }
                    }
                },
                "put": {
                    "tags": ["AI"],
                    "summary": "保存 AI provider 设置",
                    "description": "API Key 仅写入本机配置文件，不会写入日志或接口响应。",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": { "$ref": "#/components/schemas/UpdateAiSettingsRequest" }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "保存后的 AI 设置",
                            "content": {
                                "application/json": {
                                    "schema": { "$ref": "#/components/schemas/AiSettingsResponse" }
                                }
                            }
                        }
                    }
                }
            },
            "/events": {
                "get": {
                    "tags": ["事件"],
                    "summary": "WebSocket 打印进度事件",
                    "description": "连接地址为 ws://127.0.0.1:17888/api/v1/events，消息体参考 PrintEvent schema。",
                    "responses": {
                        "101": {
                            "description": "WebSocket 已升级"
                        }
                    }
                }
            }
        },
        "components": {
            "securitySchemes": {
                "bearerAuth": {
                    "type": "http",
                    "scheme": "bearer"
                }
            },
            "parameters": {
                "TemplateId": {
                    "name": "templateId",
                    "in": "path",
                    "required": true,
                    "schema": { "type": "string" }
                },
                "PrinterName": {
                    "name": "printerName",
                    "in": "path",
                    "required": true,
                    "schema": { "type": "string" }
                },
                "JobId": {
                    "name": "jobId",
                    "in": "path",
                    "required": true,
                    "schema": { "type": "string" }
                },
                "CalibrationPrinterName": {
                    "name": "printerName",
                    "in": "query",
                    "required": true,
                    "schema": { "type": "string" }
                },
                "PaperKey": {
                    "name": "paperKey",
                    "in": "query",
                    "required": true,
                    "schema": { "type": "string" }
                },
                "Dpi": {
                    "name": "dpi",
                    "in": "query",
                    "required": true,
                    "schema": { "type": "integer", "enum": [203, 300, 600] }
                }
            },
            "schemas": schemas()
        },
        "tags": [
            { "name": "文档" },
            { "name": "服务" },
            { "name": "打印机" },
            { "name": "模板" },
            { "name": "渲染" },
            { "name": "打印" },
            { "name": "校准" },
            { "name": "AI" },
            { "name": "事件" }
        ]
    })
}

fn schemas() -> Value {
    json!({
        "HealthResponse": {
            "type": "object",
            "required": ["ok", "version", "app", "serverTime"],
            "properties": {
                "ok": { "type": "boolean" },
                "version": { "type": "string" },
                "app": { "type": "string" },
                "serverTime": { "type": "string", "format": "date-time" }
            }
        },
        "ServiceInfoResponse": {
            "type": "object",
            "properties": {
                "version": { "type": "string" },
                "protocols": { "type": "array", "items": { "type": "string" } },
                "host": { "type": "string" },
                "port": { "type": "integer" },
                "httpsEnabled": { "type": "boolean" },
                "wssEnabled": { "type": "boolean" },
                "deepLink": { "type": "string" },
                "portable": { "type": "boolean" },
                "singleExe": { "type": "boolean" },
                "webview": { "type": "string" },
                "platform": { "type": "string" }
            }
        },
        "ServiceOverviewResponse": {
            "type": "object",
            "properties": {
                "service": { "$ref": "#/components/schemas/ServiceOverviewService" },
                "printers": { "$ref": "#/components/schemas/ServiceOverviewPrinters" },
                "printerQueue": { "$ref": "#/components/schemas/ServiceOverviewPrinterQueue" },
                "history": { "$ref": "#/components/schemas/ServiceOverviewHistory" },
                "templates": { "$ref": "#/components/schemas/ServiceOverviewTemplates" }
            }
        },
        "ServiceOverviewService": {
            "type": "object",
            "properties": {
                "version": { "type": "string" },
                "baseUrl": { "type": "string" },
                "host": { "type": "string" },
                "port": { "type": "integer" },
                "portable": { "type": "boolean" },
                "singleExe": { "type": "boolean" },
                "webview": { "type": "string" },
                "platform": { "type": "string" },
                "startedAt": { "type": "string", "format": "date-time" },
                "serverTime": { "type": "string", "format": "date-time" }
            }
        },
        "ServiceOverviewPrinters": {
            "type": "object",
            "properties": {
                "total": { "type": "integer" },
                "ready": { "type": "integer" },
                "warning": { "type": "integer" },
                "offline": { "type": "integer" },
                "defaultPrinter": { "type": ["string", "null"] },
                "abnormal": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PrinterInfo" }
                }
            }
        },
        "ServiceOverviewPrinterQueue": {
            "type": "object",
            "properties": {
                "totalJobs": { "type": "integer" },
                "errorJobs": { "type": "integer" },
                "pausedJobs": { "type": "integer" },
                "printingJobs": { "type": "integer" },
                "blockedJobs": { "type": "integer" },
                "activeLeprintJobs": { "type": "integer" },
                "jobs": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PrinterQueueJob" }
                },
                "readError": { "type": ["string", "null"] }
            }
        },
        "ServiceOverviewHistory": {
            "type": "object",
            "properties": {
                "todayTotal": { "type": "integer" },
                "todayCompleted": { "type": "integer" },
                "todayFailed": { "type": "integer" },
                "todayCancelled": { "type": "integer" },
                "successRate": { "type": "number" },
                "recentFailures": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PrintHistoryItem" }
                }
            }
        },
        "ServiceOverviewTemplates": {
            "type": "object",
            "properties": {
                "total": { "type": "integer" },
                "structured": { "type": "integer" },
                "html": { "type": "integer" },
                "withPrintSettings": { "type": "integer" }
            }
        },
        "UrlSchemeStatus": {
            "type": "object",
            "properties": {
                "scheme": { "type": "string" },
                "deepLink": { "type": "string" },
                "registered": { "type": "boolean" },
                "commandMatchesCurrentExecutable": { "type": "boolean" },
                "command": { "type": ["string", "null"] },
                "expectedCommand": { "type": ["string", "null"] },
                "executablePath": { "type": ["string", "null"] },
                "supported": { "type": "boolean" }
            }
        },
        "PrinterListResponse": {
            "type": "object",
            "properties": {
                "items": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PrinterInfo" }
                }
            }
        },
        "PrinterInfo": {
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "isDefault": { "type": "boolean" },
                "driverName": { "type": "string" },
                "portName": { "type": "string" },
                "status": { "$ref": "#/components/schemas/PrinterStatus" },
                "statusFlags": { "type": "array", "items": { "type": "string" } },
                "statusMessages": { "type": "array", "items": { "type": "string" } },
                "queueJobCount": { "type": "integer" }
            }
        },
        "PrinterStatus": {
            "type": "string",
            "enum": ["ready", "paused", "printing", "offline", "error", "unknown"]
        },
        "PrinterQueueJob": {
            "type": "object",
            "properties": {
                "printerName": { "type": "string" },
                "jobId": { "type": "integer" },
                "documentName": { "type": "string" },
                "status": { "$ref": "#/components/schemas/PrinterQueueJobStatus" },
                "statusFlags": { "type": "array", "items": { "type": "string" } },
                "statusMessages": { "type": "array", "items": { "type": "string" } },
                "statusText": { "type": ["string", "null"] },
                "totalPages": { "type": "integer" },
                "pagesPrinted": { "type": "integer" },
                "leprintJobId": { "type": ["string", "null"] }
            }
        },
        "PrinterQueueJobStatus": {
            "type": "string",
            "enum": ["queued", "spooling", "printing", "paused", "blocked", "error", "completed", "deleting", "unknown"]
        },
        "ClearPrinterQueueResponse": {
            "type": "object",
            "properties": {
                "printerName": { "type": "string" },
                "deleted": { "type": "integer" }
            }
        },
        "OpenPrinterDialogResponse": {
            "type": "object",
            "properties": {
                "printerName": { "type": "string" },
                "dialog": {
                    "type": "string",
                    "enum": ["preferences", "properties"]
                }
            }
        },
        "PrinterCapabilities": {
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "dpi": { "$ref": "#/components/schemas/DpiInfo" },
                "papers": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PaperInfo" }
                },
                "printableArea": { "$ref": "#/components/schemas/PrintableArea" },
                "supportsCustomPaper": { "type": "boolean" }
            }
        },
        "DpiInfo": {
            "type": "object",
            "properties": {
                "x": { "type": "integer" },
                "y": { "type": "integer" }
            }
        },
        "PaperInfo": {
            "type": "object",
            "properties": {
                "id": { "type": "string" },
                "name": { "type": "string" },
                "widthMm": { "type": "number" },
                "heightMm": { "type": "number" },
                "source": { "type": "string" }
            }
        },
        "PrintableArea": {
            "type": "object",
            "properties": {
                "leftMm": { "type": "number" },
                "topMm": { "type": "number" },
                "widthMm": { "type": "number" },
                "heightMm": { "type": "number" }
            }
        },
        "TemplateListResponse": {
            "type": "object",
            "properties": {
                "items": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/LabelTemplate" }
                }
            }
        },
        "TemplateExportResponse": {
            "type": "object",
            "properties": {
                "app": { "type": "string" },
                "schemaVersion": { "type": "integer" },
                "exportedAt": { "type": "string", "format": "date-time" },
                "templates": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/LabelTemplate" }
                }
            }
        },
        "TemplateImportPackage": {
            "type": "object",
            "required": ["templates"],
            "properties": {
                "overwrite": { "type": "boolean", "default": true },
                "templates": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/LabelTemplate" }
                }
            }
        },
        "TemplateImportResponse": {
            "type": "object",
            "properties": {
                "imported": { "type": "integer" },
                "skipped": { "type": "integer" },
                "failed": { "type": "integer" },
                "items": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/TemplateImportItem" }
                }
            }
        },
        "TemplateImportItem": {
            "type": "object",
            "properties": {
                "id": { "type": "string" },
                "name": { "type": "string" },
                "status": { "type": "string", "enum": ["imported", "skipped", "failed"] },
                "message": { "type": ["string", "null"] }
            }
        },
        "LabelTemplate": {
            "type": "object",
            "required": ["id", "name", "mode", "version", "size", "layout", "params", "components", "createdAt", "updatedAt"],
            "properties": {
                "id": { "type": "string" },
                "name": { "type": "string" },
                "mode": { "type": "string", "enum": ["structured", "html"] },
                "version": { "type": "integer" },
                "size": { "$ref": "#/components/schemas/LabelSize" },
                "layout": { "$ref": "#/components/schemas/LabelLayout" },
                "params": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/TemplateParam" }
                },
                "components": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/LabelComponent" }
                },
                "html": { "$ref": "#/components/schemas/HtmlTemplate" },
                "printSettings": { "$ref": "#/components/schemas/TemplatePrintSettings" },
                "testData": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": true
                    },
                    "description": "模板内置测试数据，供编辑器预览和测试打印使用；只允许 JSON 对象数组。"
                },
                "createdAt": { "type": "string", "format": "date-time" },
                "updatedAt": { "type": "string", "format": "date-time" }
            }
        },
        "TemplatePrintSettings": {
            "type": "object",
            "description": "模板默认打印设置。打印请求显式传入 options.paper 或 options.dpi 时优先使用请求值，否则从这里补齐。",
            "properties": {
                "printerName": { "type": "string" },
                "paperId": { "type": "string" },
                "paperName": { "type": "string" },
                "paperWidthMm": { "type": "number", "exclusiveMinimum": 0 },
                "paperHeightMm": { "type": "number", "exclusiveMinimum": 0 },
                "dpi": { "type": "integer", "enum": [203, 300, 600] },
                "scaleX": { "type": "number", "exclusiveMinimum": 0 },
                "scaleY": { "type": "number", "exclusiveMinimum": 0 },
                "placement": { "$ref": "#/components/schemas/PrintPlacement" },
                "offsetXmm": { "type": "number" },
                "offsetYmm": { "type": "number" }
            }
        },
        "LabelSize": {
            "type": "object",
            "required": ["widthMm", "heightMm", "dpi"],
            "properties": {
                "widthMm": { "type": "number", "exclusiveMinimum": 0 },
                "heightMm": { "type": "number", "exclusiveMinimum": 0 },
                "dpi": { "type": "integer", "enum": [203, 300, 600] }
            }
        },
        "LabelLayout": {
            "type": "object",
            "properties": {
                "marginLeftMm": { "type": "number" },
                "marginTopMm": { "type": "number" },
                "marginRightMm": { "type": "number" },
                "marginBottomMm": { "type": "number" },
                "rotation": { "type": "integer", "enum": [0, 90, 180, 270] },
                "mirrorX": { "type": "boolean" },
                "mirrorY": { "type": "boolean" }
            }
        },
        "TemplateParam": {
            "type": "object",
            "required": ["name", "type", "required"],
            "properties": {
                "name": { "type": "string" },
                "type": {
                    "type": "string",
                    "enum": ["string", "number", "date", "boolean", "object", "array"]
                },
                "required": { "type": "boolean" },
                "defaultValue": true,
                "description": { "type": "string" }
            }
        },
        "HtmlTemplate": {
            "type": "object",
            "required": ["content"],
            "properties": {
                "content": { "type": "string" },
                "css": { "type": "string" }
            }
        },
        "LabelComponent": {
            "type": "object",
            "description": "结构化组件。当前运行时支持 text、qrcode、barcode、rect；table 处于设计阶段，详细字段以 docs/template-schema.md 为准。",
            "required": ["id", "type", "xMm", "yMm", "widthMm", "heightMm"],
            "properties": {
                "id": { "type": "string" },
                "type": {
                    "type": "string",
                    "enum": ["text", "qrcode", "barcode", "rect"]
                },
                "name": { "type": "string" },
                "xMm": { "type": "number" },
                "yMm": { "type": "number" },
                "widthMm": { "type": "number" },
                "heightMm": { "type": "number" },
                "text": { "type": "string" },
                "binding": { "type": "string" },
                "value": { "type": "string" },
                "style": { "type": "object" }
            },
            "additionalProperties": true
        },
        "BorderStyle": {
            "type": "object",
            "properties": {
                "widthPx": { "type": "integer", "default": 0 },
                "color": { "type": "string", "default": "#000" },
                "style": { "type": "string", "enum": ["solid", "dashed", "dotted"], "default": "solid" }
            },
            "additionalProperties": false
        },
        "PreviewRequest": {
            "type": "object",
            "required": ["templateId"],
            "properties": {
                "templateId": { "type": "string" },
                "template": { "$ref": "#/components/schemas/LabelTemplate" },
                "data": { "type": "object", "additionalProperties": true },
                "options": { "$ref": "#/components/schemas/PreviewOptions" }
            }
        },
        "PreviewOptions": {
            "type": "object",
            "properties": {
                "debugGrid": { "type": "boolean" },
                "rotation": { "type": "integer", "enum": [0, 90, 180, 270] },
                "mirrorX": { "type": "boolean" },
                "mirrorY": { "type": "boolean" },
                "scaleX": { "type": "number" },
                "scaleY": { "type": "number" },
                "placement": { "$ref": "#/components/schemas/PrintPlacement" },
                "offsetXmm": { "type": "number" },
                "offsetYmm": { "type": "number" },
                "crop": { "$ref": "#/components/schemas/PreviewCrop" }
            }
        },
        "PrintPlacement": {
            "type": "string",
            "enum": [
                "topLeft",
                "topCenter",
                "topRight",
                "middleLeft",
                "center",
                "middleRight",
                "bottomLeft",
                "bottomCenter",
                "bottomRight"
            ],
            "description": "标签图贴放到最终纸张画布时的基准位置，offsetXmm / offsetYmm 在该基准上继续微调。"
        },
        "PreviewCrop": {
            "type": "object",
            "required": ["xPx", "yPx", "widthPx", "heightPx"],
            "properties": {
                "xPx": { "type": "integer" },
                "yPx": { "type": "integer" },
                "widthPx": { "type": "integer" },
                "heightPx": { "type": "integer" }
            }
        },
        "PreviewResponse": {
            "type": "object",
            "properties": {
                "imageFormat": { "type": "string", "enum": ["png"] },
                "widthPx": { "type": "integer" },
                "heightPx": { "type": "integer" },
                "dataUrl": { "type": "string" }
            }
        },
        "RenderExportResponse": {
            "type": "object",
            "properties": {
                "imageFormat": { "type": "string", "enum": ["png"] },
                "widthPx": { "type": "integer" },
                "heightPx": { "type": "integer" },
                "fileName": { "type": "string" },
                "path": { "type": "string" },
                "dataUrl": { "type": "string" }
            }
        },
        "CreatePrintJobRequest": {
            "type": "object",
            "properties": {
                "printerName": {
                    "type": "string",
                    "description": "目标打印机名称。使用 templateId 且模板保存了 printSettings.printerName 时可以省略或传空字符串。"
                },
                "templateId": { "type": "string" },
                "html": { "type": "string" },
                "css": { "type": "string" },
                "copies": {
                    "type": "integer",
                    "minimum": 1,
                    "default": 1,
                    "description": "每条 data 打印几份，最终标签张数为 data.length * copies。"
                },
                "data": {
                    "type": "array",
                    "items": { "type": "object", "additionalProperties": true }
                },
                "options": { "$ref": "#/components/schemas/PrintJobOptions" }
            }
        },
        "PrintJobOptions": {
            "allOf": [
                { "$ref": "#/components/schemas/PreviewOptions" },
                {
                    "type": "object",
                    "properties": {
                        "dpi": { "type": "integer", "enum": [203, 300, 600] },
                        "paper": { "$ref": "#/components/schemas/PrintPaper" },
                        "submitMode": { "$ref": "#/components/schemas/PrintSubmitMode" }
                    }
                }
            ]
        },
        "PrintSubmitMode": {
            "type": "string",
            "enum": ["compatibility", "bitmapOnly", "monochromeOnly", "chromiumBitmap"],
            "description": "打印提交模式。默认使用 monochromeOnly 稳定模式；bitmapOnly 和 compatibility 用于诊断 GDI 驱动兼容性，chromiumBitmap 用于实验性 WebView2/Chromium 位图打印。"
        },
        "PrintPaper": {
            "type": "object",
            "required": ["widthMm", "heightMm"],
            "properties": {
                "widthMm": { "type": "number" },
                "heightMm": { "type": "number" }
            }
        },
        "CreatePrintJobResponse": {
            "type": "object",
            "properties": {
                "jobId": { "type": "string" },
                "status": { "$ref": "#/components/schemas/PrintJobStatus" },
                "totalItems": { "type": "integer" },
                "copies": { "type": "integer" }
            }
        },
        "PrintJobStatusResponse": {
            "type": "object",
            "properties": {
                "jobId": { "type": "string" },
                "status": { "$ref": "#/components/schemas/PrintJobStatus" },
                "progress": { "$ref": "#/components/schemas/PrintProgress" },
                "printerName": { "type": ["string", "null"] },
                "createdAt": { "type": ["string", "null"], "format": "date-time" },
                "updatedAt": { "type": ["string", "null"], "format": "date-time" },
                "message": { "type": ["string", "null"] }
            }
        },
        "PrintProgress": {
            "type": "object",
            "properties": {
                "rendered": { "type": "integer" },
                "printed": { "type": "integer" },
                "total": { "type": "integer" }
            }
        },
        "PrintJobStatus": {
            "type": "string",
            "enum": ["queued", "rendering", "spooling", "printing", "completed", "failed", "cancelled"]
        },
        "HistoryResponse": {
            "type": "object",
            "properties": {
                "items": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/PrintHistoryItem" }
                },
                "page": { "type": "integer" },
                "pageSize": { "type": "integer" }
            }
        },
        "ClearHistoryResponse": {
            "type": "object",
            "properties": {
                "deleted": { "type": "integer" }
            }
        },
        "PrintHistoryItem": {
            "type": "object",
            "properties": {
                "id": { "type": "integer" },
                "jobId": { "type": "string" },
                "printerName": { "type": "string" },
                "templateId": { "type": ["string", "null"] },
                "status": { "$ref": "#/components/schemas/PrintJobStatus" },
                "summaryJson": { "type": "string" },
                "createdAt": { "type": "string", "format": "date-time" }
            }
        },
        "PrinterCalibration": {
            "type": "object",
            "required": ["printerName", "paperKey", "dpi"],
            "properties": {
                "printerName": { "type": "string" },
                "paperKey": { "type": "string" },
                "dpi": { "type": "integer", "enum": [203, 300, 600] },
                "offsetXmm": { "type": "number" },
                "offsetYmm": { "type": "number" },
                "scaleX": { "type": "number" },
                "scaleY": { "type": "number" },
                "placement": { "$ref": "#/components/schemas/PrintPlacement" },
                "rotation": { "type": "integer", "enum": [0, 90, 180, 270] },
                "mirrorX": { "type": "boolean" },
                "mirrorY": { "type": "boolean" },
                "updatedAt": { "type": "string", "format": "date-time" }
            }
        },
        "GenerateTemplateRequest": {
            "type": "object",
            "required": ["scenario", "labelSize"],
            "properties": {
                "scenario": { "type": "string" },
                "labelSize": {
                    "type": "object",
                    "required": ["widthMm", "heightMm"],
                    "properties": {
                        "widthMm": { "type": "number" },
                        "heightMm": { "type": "number" }
                    }
                },
                "fields": {
                    "type": "array",
                    "items": { "$ref": "#/components/schemas/AiField" }
                },
                "requirements": { "type": "string" }
            }
        },
        "AiField": {
            "type": "object",
            "required": ["name", "label"],
            "properties": {
                "name": { "type": "string" },
                "label": { "type": "string" },
                "type": { "type": "string" }
            }
        },
        "GenerateTemplateResponse": {
            "type": "object",
            "properties": {
                "template": { "$ref": "#/components/schemas/LabelTemplate" },
                "source": { "type": "string", "enum": ["mock", "provider"] }
            }
        },
        "AiSettingsResponse": {
            "type": "object",
            "properties": {
                "enabled": { "type": "boolean" },
                "baseUrl": { "type": "string" },
                "model": { "type": "string" },
                "hasApiKey": { "type": "boolean" },
                "timeoutSecs": { "type": "integer", "minimum": 5, "maximum": 180 }
            }
        },
        "UpdateAiSettingsRequest": {
            "type": "object",
            "required": ["enabled", "baseUrl", "model"],
            "properties": {
                "enabled": { "type": "boolean" },
                "baseUrl": { "type": "string" },
                "model": { "type": "string" },
                "apiKey": { "type": "string", "description": "留空或省略表示沿用已保存密钥。" },
                "timeoutSecs": { "type": "integer", "minimum": 5, "maximum": 180 }
            }
        },
        "PrintEvent": {
            "type": "object",
            "properties": {
                "type": { "type": "string", "enum": ["print.job.updated", "print.job.failed"] },
                "jobId": { "type": "string" },
                "status": { "$ref": "#/components/schemas/PrintJobStatus" },
                "progress": { "$ref": "#/components/schemas/PrintProgress" },
                "message": { "type": ["string", "null"] }
            }
        },
        "ErrorResponse": {
            "type": "object",
            "required": ["ok", "error"],
            "properties": {
                "ok": { "type": "boolean", "const": false },
                "error": {
                    "type": "object",
                    "required": ["code", "message", "details"],
                    "properties": {
                        "code": {
                            "type": "string",
                            "enum": [
                                "SERVICE_NOT_READY",
                                "UNAUTHORIZED",
                                "FORBIDDEN_ORIGIN",
                                "INVALID_TEMPLATE",
                                "INVALID_DATA",
                                "TEMPLATE_NOT_FOUND",
                                "PRINTER_NOT_FOUND",
                                "PRINTER_OFFLINE",
                                "PAPER_NOT_SUPPORTED",
                                "CUSTOM_PAPER_FAILED",
                                "WEBVIEW2_NOT_FOUND",
                                "WEBVIEW2_INSTALL_FAILED",
                                "RENDER_TIMEOUT",
                                "WEBVIEW_CAPTURE_FAILED",
                                "BITMAP_PROCESS_FAILED",
                                "GDI_START_DOC_FAILED",
                                "GDI_START_PAGE_FAILED",
                                "GDI_DRAW_FAILED",
                                "GDI_END_DOC_FAILED",
                                "JOB_CANCELLED",
                                "INTERNAL_ERROR"
                            ]
                        },
                        "message": { "type": "string" },
                        "details": {
                            "type": "object",
                            "additionalProperties": true
                        }
                    }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_contains_current_version_and_core_paths() {
        let spec = openapi_spec();

        assert_eq!(spec["info"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(spec["paths"]["/health"].is_object());
        assert!(spec["paths"]["/templates/preview"].is_object());
        assert!(spec["paths"]["/print/jobs"].is_object());
        assert!(spec["components"]["schemas"]["LabelTemplate"].is_object());
        assert!(spec["components"]["schemas"]["PrintSubmitMode"]["enum"]
            .as_array()
            .expect("打印提交模式枚举应存在")
            .contains(&json!("chromiumBitmap")));
        assert!(
            spec["components"]["schemas"]["ErrorResponse"]["properties"]["error"]["properties"]
                ["code"]["enum"]
                .as_array()
                .expect("错误码枚举应存在")
                .contains(&json!("PRINTER_NOT_FOUND"))
        );
    }
}
