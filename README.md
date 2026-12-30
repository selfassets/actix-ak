# Actix-AK

一个使用 Actix-web 框架开发的 AkShare 风格数据服务，提供股票、期货及银行、债券、外汇、宏观经济等金融数据 API。

> ⚠️ **免责声明**: 本项目仅供学习和研究使用，不构成任何投资建议。数据来源于公开API，准确性和实时性不作保证，请勿用于实际交易决策。

## 功能特性

- 🚀 基于 Actix-web 高性能异步框架
- 📊 股票信息查询
- 🔮 期货实时数据查询（新浪数据源）
- 🌍 外盘期货实时行情（LME金属、COMEX贵金属等）
- 🏦 银行、债券、外汇、基金、数字货币及宏观经济等 AK 数据接口
- 📈 历史数据获取
- 🔍 股票/期货列表查询
- 📋 商品期权手续费查询
- 🏥 健康检查接口
- 📝 结构化API响应
- ⏱️ 请求超时保护（防止连接挂起）
- 📖 **Swagger UI 接口文档**（开发模式）

## API 接口

### 健康检查

```
GET /api/v1/health
```

### AK 模块相关接口

#### 获取 AK 模块信息

```
GET /api/v1/ak/info
```

#### 获取经济政策不确定性指数 (EPU Index)

```
GET /api/v1/ak/article_epu_index?symbol=China
```

#### 获取美联储 FRED-MD 月度宏观数据

```
GET /api/v1/ak/fred_md?date=2023-03
```

#### 获取美联储 FRED-QD 季度宏观数据

```
GET /api/v1/ak/fred_qd?date=2023-03
```

#### 获取 Oxford-Man 实际波动率数据

```
GET /api/v1/ak/article_oman_rv?symbol=FTSE&index=rk_th2
```

#### 获取 Risk Lab 实际波动率数据

```
GET /api/v1/ak/article_rlab_rv?symbol=39693
```

### 股票相关接口

#### 获取股票列表

```
GET /api/v1/ak/stocks?limit=10
```

#### 获取单个股票信息

```
GET /api/v1/ak/stocks/{symbol}
```

#### 获取股票历史数据

```
GET /api/v1/ak/stocks/{symbol}/history?limit=30
```

### 期货相关接口

#### 获取期货列表（主力合约）

```
GET /api/v1/ak/futures?exchange=DCE&limit=10
```

#### 获取单个期货合约信息

```
GET /api/v1/ak/futures/{symbol}
```

#### 获取期货历史数据

```
GET /api/v1/ak/futures/{symbol}/history?limit=30
```

#### 获取支持的交易所列表

```
GET /api/v1/ak/futures/exchanges
```

#### 批量获取期货数据

```
POST /api/v1/ak/futures/batch
Content-Type: application/json

["CU2405", "AL2405", "ZN2405"]
```

#### 获取外盘期货品种列表

```
GET /api/v1/ak/futures/foreign/symbols
```

#### 获取外盘期货实时行情

```
POST /api/v1/ak/futures/foreign/realtime
Content-Type: application/json

["CAD", "AHD", "ZSD", "NID"]
```

支持的外盘期货品种：

- **LME金属**: CAD(伦铜), AHD(伦铝), ZSD(伦锌), NID(伦镍), PBD(伦铅), SND(伦锡)
- **COMEX贵金属**: GC(黄金), SI(白银)
- **NYMEX能源**: CL(原油)

#### 期货结算与现货专题数据

交易所结算价、期转现、期货库存及现货基差等接口统一使用 `/api/v1/ak/futures_settle` 路径前缀。

```text
GET /api/v1/ak/futures_settle/settle_shfe?date=20240102
GET /api/v1/ak/futures_settle/spot_price?date=20240430
```

接口列表和参数说明见[期货结算与现货专题文档](docs/ak/futures_settle/01-futures_settle.md)。

### 商品期权手续费

项目内置 AkShare 的九期网商品期权手续费接口，可先查询可用品种，再按品种名称查询手续费及合约行情。

```python
import akshare as ak

# 查询商品期权手续费品种及代码
symbol_df = ak.option_fee_symbol_9qihuo()
print(symbol_df)

# 查询工业硅期权手续费（默认品种）
fee_df = ak.option_fee_9qihuo(symbol="工业硅期权")
print(fee_df)
```

完整字段说明、参数规则及异常处理请参阅 [商品期权手续费文档](docs/ak/option/01-option-fees.md)。

## 期货合约代码说明

支持的交易所及合约格式：

- **大连商品交易所 (DCE)**: A2405, M2405, Y2405, C2405, L2405, V2405, PP2405, J2405, JM2405, I2405
- **郑州商品交易所 (CZCE)**: WH405, CF405, SR405, TA405, OI405, RM405, MA405, ZC405, FG405
- **上海期货交易所 (SHFE)**: CU2405, AL2405, ZN2405, PB2405, NI2405, AU2406, AG2406, RB2405, HC2405, RU2405
- **上海国际能源交易中心 (INE)**: SC2405, NR2405, LU2405
- **中国金融期货交易所 (CFFEX)**: IF2404, IC2404, IH2404, T2406, TF2406

## 快速开始

### 安装依赖

```bash
cargo build
```

### 运行服务

```bash
# 普通运行
cargo run

# 开发模式（启用 Swagger UI） 
cargo run --features swagger
```

服务将在 `http://127.0.0.1:8080` 启动

### Swagger UI

开发模式下（`--features swagger`），可以访问在线接口文档：

- **Swagger UI**: <http://127.0.0.1:8080/swagger-ui/>
- **OpenAPI JSON**: <http://127.0.0.1:8080/api-docs/openapi.json>

> 注：Swagger UI 和 API 文档路径不需要 Token 认证

### VS Code 快速执行 Cargo 命令

安装推荐的 `rust-analyzer` 扩展后，在命令面板（`Cmd/Ctrl+Shift+P`）中选择 **Tasks: Run Task**，即可执行预设的 Cargo 构建、检查、测试、格式化和运行任务。运行任务包括主 API、启用 Swagger 的主 API，以及注册中心。

### 测试接口

```bash
# 健康检查
curl http://127.0.0.1:8080/api/v1/health

# 获取期货列表
curl http://127.0.0.1:8080/api/v1/ak/futures

# 获取铜期货主力合约信息
curl http://127.0.0.1:8080/api/v1/ak/futures/CU2405

# 获取大商所期货列表
curl "http://127.0.0.1:8080/api/v1/ak/futures?exchange=DCE&limit=5"

# 获取交易所列表
curl http://127.0.0.1:8080/api/v1/ak/futures/exchanges

# 批量获取期货数据
curl -X POST http://127.0.0.1:8080/api/v1/ak/futures/batch \
  -H "Content-Type: application/json" \
  -d '["CU2405", "AL2405", "ZN2405"]'

# 获取外盘期货品种列表
curl http://127.0.0.1:8080/api/v1/ak/futures/foreign/symbols

# 获取外盘期货实时行情（LME金属）
curl -X POST http://127.0.0.1:8080/api/v1/ak/futures/foreign/realtime \
  -H "Content-Type: application/json" \
  -d '["CAD", "AHD", "ZSD", "NID"]'

# 获取期货历史数据
curl "http://127.0.0.1:8080/api/v1/ak/futures/CU2405/history?limit=10"
```

## 项目结构

```
src/
├── main.rs                  # 应用入口
├── config.rs                # 配置加载
├── modules/
│   ├── mod.rs               # 挂载 /api/v1 路由
│   ├── health/              # 健康检查模块
│   ├── api_docs/            # OpenAPI 文档（swagger feature）
│   └── ak/
│       ├── api.rs           # AK 子模块路由聚合
│       ├── dto.rs           # AK 通用 DTO
│       ├── service.rs       # AK 通用业务逻辑
│       ├── bank/            # 银行业务
│       ├── bond/             # 债券业务
│       ├── futures/          # 期货行情与数据
│       ├── futures_settle/   # 期货结算及期现专题
│       ├── stock/            # 股票业务
│       └── ...               # 外汇、宏观、基金等业务模块
└── shared/
    ├── dto/                  # 通用响应 DTO
    ├── middleware/           # 共享中间件
    └── service/              # 共享服务
```

## 数据源说明

### 期货数据

- **实时数据**: 新浪财经期货API
- **外盘数据**: 新浪财经外盘期货API（LME、COMEX、NYMEX）
- **数据更新**: 交易时间内实时更新
- **支持合约**: 国内四大期货交易所主力合约 + 外盘主要品种
- **超时保护**: 30秒请求超时，10秒连接超时

### 股票数据

- **股票列表、实时行情与历史 K 线**: 通过新浪财经接口获取

## 扩展功能

当前版本的扩展计划：

1. **更多数据源**：集成Wind、同花顺、东方财富等数据API
2. **数据库支持**：添加PostgreSQL或MongoDB存储历史数据
3. **缓存机制**：使用Redis缓存热门合约数据
4. **认证授权**：添加JWT认证和API限流
5. **WebSocket**：实时期货价格推送
6. **监控日志**：集成Prometheus和日志聚合
7. **期权数据**：添加期权合约数据支持

## 开发环境

- Rust 1.70+
- Cargo
- Actix-web 4.4
