# AkShare Backend API 文档

基于 Rust Actix-web 实现的期货和股票数据 RESTful API 服务。

## 基础信息

- **Base URL**: `https://byteappua-actix-ak.zeabur.app/api/v1`
- **认证方式**: Bearer Token
- **请求头**: `Authorization: Bearer <token>`

## Swagger UI（开发模式）

开发模式下启动服务可访问在线接口文档：

```bash
cargo run --features swagger
```

- **Swagger UI**: <http://localhost:8080/swagger-ui/>
- **OpenAPI JSON**: <http://localhost:8080/api-docs/openapi.json>

> 注：Swagger UI 路径不需要 Token 认证

## 目录

- [健康检查](02-health)
- [AK 模块接口](ak/01-index.md)
  - [银行监管接口](ak/02-bank.md)
- [期货接口](03-futures)
- [商品期权手续费](04-option)
- [股票接口](05-stocks)
- [注册中心](06-registry)
- [前端项目](07-web)

---

## 快速开始

### 认证示例

```bash
curl -X GET "https://byteappua-actix-ak.zeabur.app/api/v1/health" \
  -H "Authorization: Bearer 12345678"
```

### 响应格式

所有接口返回统一的 JSON 格式：

```json
{
  "success": true,
  "data": { ... },
  "error": null
}
```

错误响应：

```json
{
  "success": false,
  "data": null,
  "error": "错误信息"
}
```
