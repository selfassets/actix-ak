# Actix-AK API 文档

基于 Rust 和 Actix-web 的金融数据 RESTful API 服务，按 AK 业务域组织股票、期货、银行、债券、外汇和宏观经济等接口。

## 基础信息

- **Base URL**: `https://byteappua-actix-ak.zeabur.app/api/v1`
- **认证方式**: Bearer Token
- **请求头**: `Authorization: Bearer <token>`

## Swagger UI（开发模式）

开发模式下启动服务可访问在线接口文档：

```bash
cargo run -p actix-ak --features swagger
```

- **Swagger UI**: <http://localhost:8080/swagger-ui/>
- **OpenAPI JSON**: <http://localhost:8080/api-docs/openapi.json>

> 注：Swagger UI 路径不需要 Token 认证

## 本地启动

项目包含 Rust API 后端和 Next.js Web 前端。当前需要安装 Rust、Cargo 和 pnpm。

### 启动 API 后端

在项目根目录执行：

```bash
cd /Users/macmima1234/Documents/GitHub/actix-ak
cargo run -p actix-ak
```

启用 Swagger UI：

```bash
cargo run -p actix-ak --features swagger
```

服务默认监听 `http://127.0.0.1:8080`，配置文件为项目根目录下的 `config.json`。可以通过环境变量覆盖配置，例如：

```bash
API_KEY=12345678 SERVER_PORT=8080 cargo run -p actix-ak
```

验证服务：

```bash
curl http://127.0.0.1:8080/api/v1/health
```

### 启动 Web 前端

新开一个终端，在项目根目录执行：

```bash
cd web
pnpm install
cp .env.example .env.local
pnpm dev
```

前端默认访问 <http://localhost:3000>。在 `.env.local` 中配置后端地址：

```env
NEXT_PUBLIC_API_BASE_URL=http://localhost:8080/api/v1
NEXT_PUBLIC_API_TOKEN=12345678
```

详细说明参见 [前端项目](web/01-web.md)。

### 使用 Docker 启动后端和注册中心

在项目根目录执行：

```bash
docker compose up --build
```

该命令会启动：

- API 后端：<http://localhost:8080>
- 注册中心：<http://localhost:8081>

停止服务：

```bash
docker compose down
```

如只需启动注册中心：

```bash
cargo run -p registry-server
```

详细说明参见 [注册中心](registry/01-registry.md)。

## 目录

- [健康检查](health/01-health.md)
- [AK 模块接口](ak/01-index.md)
  - [Alternative 数据源](ak/alternative/01-alternative.md)
  - [银行监管接口](ak/bank/01-bank.md)
  - [债券市场接口](ak/bond/01-bond.md)
  - [量化计算接口](ak/cal/01-cal.md)
  - [加密货币接口](ak/crypto/01-crypto.md)
  - [货币汇率接口](ak/currency/01-currency.md)
  - [能源与碳交易接口](ak/energy/01-energy.md)
  - [外汇行情接口](ak/forex/01-forex.md)
  - [财富榜接口](ak/fortune/01-fortune.md)
  - [基金接口](ak/fund/01-fund.md)
  - [期货行情接口](ak/futures/01-futures.md)
  - [期货结算与现货专题](ak/futures_settle/01-futures_settle.md)
  - [拆借利率接口](ak/interest_rate/01-interest_rate.md)
  - [国家统计局宏观接口](ak/macro_cnbs/01-macro_cnbs.md)
  - [宏观经济数据接口](ak/macro_data/01-macro_data.md)
  - [百度迁徙接口](ak/migration/01-migration.md)
  - [商品期权手续费](ak/option/01-option-fees.md)
  - [股票接口](ak/stock/01-stocks.md)

## 独立子项目

- [注册中心](registry/01-registry.md)
- [前端项目](web/01-web.md)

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
