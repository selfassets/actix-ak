use super::StockParams;
use serde_json::{Map, Value};

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let get = |key: &str, default: &'static str| -> &str {
        params.get(key).map(String::as_str).unwrap_or(default)
    };
    let rows = match function {
        "stock_analyst_rank_em" => {
            let year = get("year", "2024");
            let data = eastmoney(
                "https://data.eastmoney.com/dataapi/invest/list",
                &[
                    ("sortColumns", "YEAR_YIELD"),
                    ("sortTypes", "-1"),
                    ("pageSize", "500"),
                    ("pageNumber", "1"),
                    ("reportName", "RPT_ANALYST_INDEX_RANK"),
                    ("columns", "ALL"),
                    ("source", "WEB"),
                    ("client", "WEB"),
                    ("filter", &format!("(YEAR=\"{year}\")")),
                    ("distinct", "ANALYST_CODE"),
                    ("limit", "top100"),
                ],
                true,
            )
            .await?;
            let raw = data_array(&data);
            let mut mapped = Vec::new();
            for (i, row) in raw.iter().enumerate() {
                let values = row
                    .as_object()
                    .map(|o| o.values().cloned().collect::<Vec<_>>())
                    .unwrap_or_default();
                let names = [
                    "分析师ID",
                    "分析师名称",
                    "更新日期",
                    "年度",
                    "分析师单位",
                    "_",
                    "年度指数",
                    "年收益率",
                    "3个月收益率",
                    "6个月收益率",
                    "12个月收益率",
                    "成分股个数",
                    "最新个股评级-股票名称",
                    "_",
                    "最新个股评级-股票代码",
                    "_",
                    "行业代码",
                    "行业",
                ];
                let mut obj = Map::new();
                obj.insert("序号".into(), json!(i + 1));
                for (idx, value) in values.iter().enumerate() {
                    if let Some(name) = names.get(idx) {
                        if *name != "_" {
                            obj.insert(
                                if *name == "年收益率" {
                                    format!("{year}年收益率")
                                } else {
                                    (*name).into()
                                },
                                value.clone(),
                            );
                        }
                    }
                }
                mapped.push(Value::Object(obj));
            }
            Value::Array(mapped)
        }
        "stock_analyst_detail_em" => {
            let aid = get("analyst_id", "11000200926");
            let indicator = get("indicator", "最新跟踪成分股");
            let report = match indicator {
                "最新跟踪成分股" => "RPT_RESEARCHER_NTCSTOCK",
                "历史跟踪成分股" => "RPT_RESEARCHER_HISTORYSTOCK",
                "历史指数" => "RPT_RESEARCHER_DETAILS",
                _ => return Err(format!("未知 indicator: {indicator}")),
            };
            let url = "https://datacenter.eastmoney.com/special/api/data/v1/get";
            let filter = format!("(ANALYST_CODE=\"{aid}\")");
            let mut query = vec![
                ("reportName", report),
                ("columns", "ALL"),
                ("source", "WEB"),
                ("client", "WEB"),
                ("filter", &filter),
            ];
            if indicator != "历史指数" {
                query.extend([
                    ("sortColumns", "CHANGE_DATE"),
                    ("sortTypes", "-1"),
                    ("pageNumber", "1"),
                    ("pageSize", "1000"),
                ]);
            } else {
                query.extend([("sortColumns", "TRADE_DATE"), ("sortTypes", "-1")]);
            }
            let data = eastmoney(url, &query, true).await?;
            let names: &[(&str, &str)] = if indicator == "历史指数" {
                &[("TRADE_DATE", "date"), ("INDEX_HVALUE", "value")]
            } else if indicator == "最新跟踪成分股" {
                &[
                    ("SECURITY_CODE", "股票代码"),
                    ("SECURITY_NAME_ABBR", "股票名称"),
                    ("CHANGE_DATE", "调入日期"),
                    ("RATING_DATE", "最新评级日期"),
                    ("RATING_NAME", "当前评级名称"),
                    ("CLOSE_FORWARD_ADJPRICE", "成交价格(前复权)"),
                    ("NEW_PRICE", "最新价格"),
                    ("CURRENT_CHANGE", "阶段涨跌幅"),
                ]
            } else {
                &[
                    ("SECURITY_CODE", "股票代码"),
                    ("SECURITY_NAME_ABBR", "股票名称"),
                    ("CHANGE_DATE", "调入日期"),
                    ("BFCHANGE_DATE", "调出日期"),
                    ("RATING_NAME", "调入时评级名称"),
                    ("REASON", "调出原因"),
                    ("CHANGE_RATE", "累计涨跌幅"),
                ]
            };
            translate_rows(data_array(&data), names, true)
        }
        "stock_cg_equity_mortgage_cninfo" => {
            let date = date_iso(get("date", "20260930"))?;
            cninfo("p_sysapi1094", &[("tdate", &date)])
                .await?
                .pipe_rows(
                    &[
                        "质押解除数量",
                        "股票简称",
                        "公告日期",
                        "质押事项",
                        "质权人",
                        "出质人",
                        "股票代码",
                        "占总股本比例",
                        "累计质押占总股本比例",
                        "质押数量",
                    ],
                    &[
                        "股票代码",
                        "股票简称",
                        "公告日期",
                        "出质人",
                        "质权人",
                        "质押数量",
                        "占总股本比例",
                        "质押解除数量",
                        "质押事项",
                        "累计质押占总股本比例",
                    ],
                )
        }
        "stock_cg_guarantee_cninfo" => {
            let symbol = market_code(get("symbol", "全部"))?;
            let start = date_iso(get("start_date", "20251108"))?;
            let end = date_iso(get("end_date", "20261113"))?;
            cninfo(
                "p_sysapi1054",
                &[("sdate", &start), ("edate", &end), ("market", symbol)],
            )
            .await?
            .pipe_rows(
                &[
                    "公告统计区间",
                    "担保金融占净资产比例",
                    "担保金额",
                    "担保笔数",
                    "证券简称",
                    "证券代码",
                    "归属于母公司所有者权益",
                ],
                &[
                    "证券代码",
                    "证券简称",
                    "公告统计区间",
                    "担保笔数",
                    "担保金额",
                    "归属于母公司所有者权益",
                    "担保金融占净资产比例",
                ],
            )
        }
        "stock_cg_lawsuit_cninfo" => {
            let symbol = market_code(get("symbol", "全部"))?;
            let start = date_iso(get("start_date", "20251108"))?;
            let end = date_iso(get("end_date", "20261113"))?;
            cninfo(
                "p_sysapi1055",
                &[("sdate", &start), ("edate", &end), ("market", symbol)],
            )
            .await?
            .pipe_rows(
                &[
                    "公告统计区间",
                    "诉讼金额",
                    "诉讼次数",
                    "证券简称",
                    "证券代码",
                ],
                &[
                    "证券代码",
                    "证券简称",
                    "公告统计区间",
                    "诉讼次数",
                    "诉讼金额",
                ],
            )
        }
        "stock_hold_control_cninfo" => {
            let symbol = match get("symbol", "全部") {
                "单独控制" => "069001",
                "实际控制人" => "069002",
                "一致行动人" => "069003",
                "家族控制" => "069004",
                "全部" => "",
                s => return Err(format!("未知 symbol: {s}")),
            };
            cninfo("p_sysapi1033", &[("ctype", symbol)])
                .await?
                .pipe_rows(
                    &[
                        "控股比例",
                        "控股数量",
                        "证券简称",
                        "实际控制人名称",
                        "直接控制人名称",
                        "控制类型",
                        "证券代码",
                        "变动日期",
                    ],
                    &[
                        "证券代码",
                        "证券简称",
                        "变动日期",
                        "实际控制人名称",
                        "控股数量",
                        "控股比例",
                        "直接控制人名称",
                        "控制类型",
                    ],
                )
        }
        "stock_hold_management_detail_cninfo" => {
            let symbol = match get("symbol", "增持") {
                "增持" => "B",
                "减持" => "S",
                s => return Err(format!("未知 symbol: {s}")),
            };
            let (start, end) = last_year_range();
            cninfo(
                "p_sysapi1030",
                &[("sdate", &start), ("edate", &end), ("varytype", symbol)],
            )
            .await?
            .pipe_rows(
                &[
                    "证券简称",
                    "公告日期",
                    "高管姓名",
                    "期末市值",
                    "成交均价",
                    "证券代码",
                    "变动比例",
                    "变动数量",
                    "截止日期",
                    "期末持股数量",
                    "期初持股数量",
                    "变动人与董监高关系",
                    "董监高职务",
                    "董监高姓名",
                    "数据来源",
                    "持股变动原因",
                ],
                &[
                    "证券代码",
                    "证券简称",
                    "截止日期",
                    "公告日期",
                    "高管姓名",
                    "董监高姓名",
                    "董监高职务",
                    "变动人与董监高的关系",
                    "期初持股数量",
                    "期末持股数量",
                    "变动数量",
                    "变动比例",
                    "成交均价",
                    "期末市值",
                    "持股变动原因",
                    "数据来源",
                ],
            )
        }
        "stock_share_change_all_cninfo" => {
            let symbol = market_code(get("symbol", "全部"))?;
            cninfo("p_sysapi1029", &[("market", symbol)])
                .await?
                .pipe_rows(
                    &[
                        "已流通股份",
                        "总股本",
                        "交易市场",
                        "证券简称",
                        "公告日期",
                        "变动原因",
                        "证券代码",
                        "变动日期",
                        "流通受限股份",
                        "已流通比例",
                    ],
                    &[
                        "证券代码",
                        "证券简称",
                        "交易市场",
                        "公告日期",
                        "变动日期",
                        "变动原因",
                        "总股本",
                        "已流通股份",
                        "已流通比例",
                        "流通受限股份",
                    ],
                )
        }
        "stock_hold_num_cninfo" => {
            let date = get("date", "20260930");
            cninfo("p_sysapi1034", &[("rdate", date)]).await?.pipe_rows(
                &[
                    "本期人均持股数量",
                    "股东人数增幅",
                    "上期股东人数",
                    "本期股东人数",
                    "证券简称",
                    "证券代码",
                    "人均持股数量增幅",
                    "变动日期",
                    "上期人均持股数量",
                ],
                &[
                    "证券代码",
                    "证券简称",
                    "变动日期",
                    "本期股东人数",
                    "上期股东人数",
                    "股东人数增幅",
                    "本期人均持股数量",
                    "上期人均持股数量",
                    "人均持股数量增幅",
                ],
            )
        }
        "stock_industry_pe_ratio_cninfo" => {
            let code = match get("symbol", "证监会行业分类") {
                "证监会行业分类" => "008001",
                "国证行业分类" => "008200",
                s => return Err(format!("未知 symbol: {s}")),
            };
            let date = date_iso(get("date", "20261113"))?;
            cninfo("p_sysapi1087", &[("tdate", &date), ("sortcode", code)])
                .await?
                .pipe_rows(
                    &[
                        "行业层级",
                        "静态市盈率-算术平均",
                        "静态市盈率-中位数",
                        "静态市盈率-加权平均",
                        "净利润-静态",
                        "行业名称",
                        "行业编码",
                        "行业分类",
                        "总市值-静态",
                        "纳入计算公司数量",
                        "变动日期",
                        "公司数量",
                    ],
                    &[
                        "变动日期",
                        "行业分类",
                        "行业层级",
                        "行业编码",
                        "行业名称",
                        "公司数量",
                        "纳入计算公司数量",
                        "总市值-静态",
                        "净利润-静态",
                        "静态市盈率-加权平均",
                        "静态市盈率-中位数",
                        "静态市盈率-算术平均",
                    ],
                )
        }
        "stock_new_gh_cninfo" => cninfo("p_sysapi1098", &[]).await?.pipe_rows(
            &[
                "公司名称",
                "上会日期",
                "审核类型",
                "审议内容",
                "审核结果",
                "审核公告日",
            ],
            &[
                "公司名称",
                "上会日期",
                "审核类型",
                "审议内容",
                "审核结果",
                "审核公告日",
            ],
        ),
        "stock_new_ipo_cninfo" => cninfo("p_sysapi1097", &[("timetype", "36"), ("market", "ALL")])
            .await?
            .pipe_rows(
                &[
                    "摇号结果公告日",
                    "中签公告日",
                    "证券简称",
                    "上市日期",
                    "中签缴款日",
                    "申购日期",
                    "发行价",
                    "证劵代码",
                    "上网发行中签率",
                    "总发行数量",
                    "发行市盈率",
                    "上网发行数量",
                    "网上申购上限",
                ],
                &[
                    "证劵代码",
                    "证券简称",
                    "上市日期",
                    "申购日期",
                    "发行价",
                    "总发行数量",
                    "发行市盈率",
                    "上网发行中签率",
                    "摇号结果公告日",
                    "中签公告日",
                    "中签缴款日",
                    "网上申购上限",
                    "上网发行数量",
                ],
            ),
        "stock_rating_forecast_cninfo" => {
            let date = date_iso(get("date", "20230817"))?;
            cninfo("p_sysapi1089", &[("tdate", &date)])
                .await?
                .pipe_rows(
                    &[
                        "证券简称",
                        "发布日期",
                        "前一次投资评级",
                        "评级变化",
                        "目标价格-上限",
                        "是否首次评级",
                        "投资评级",
                        "研究员名称",
                        "研究机构简称",
                        "目标价格-下限",
                        "证券代码",
                    ],
                    &[
                        "证券代码",
                        "证券简称",
                        "发布日期",
                        "研究机构简称",
                        "研究员名称",
                        "投资评级",
                        "是否首次评级",
                        "评级变化",
                        "前一次投资评级",
                        "目标价格-下限",
                        "目标价格-上限",
                    ],
                )
        }
        "stock_news_cjzc_em" => {
            let url = "https://np-listapi.eastmoney.com/comm/web/getNewsByColumns";
            let common = [
                ("client", "web"),
                ("biz", "web_news_col"),
                ("column", "1207"),
                ("order", "1"),
                ("needInteractData", "0"),
                ("page_index", "1"),
                ("page_size", "200"),
                ("req_trace", "1710314682980"),
                (
                    "fields",
                    "code,showTime,title,mediaName,summary,image,url,uniqueUrl,Np_dst",
                ),
            ];
            let first = fetch_json(url, &common).await?;
            let mut list = first["data"]["list"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let mut next_query = common.to_vec();
            next_query[5].1 = "2";
            let next = fetch_json(url, &next_query).await?;
            list.extend(next["data"]["list"].as_array().cloned().unwrap_or_default());
            translate_rows(
                list,
                &[
                    ("title", "标题"),
                    ("summary", "摘要"),
                    ("showTime", "发布时间"),
                    ("uniqueUrl", "链接"),
                ],
                false,
            )
        }
        "stock_news_global_em" => {
            let data = fetch_json(
                "https://np-weblist.eastmoney.com/comm/web/getFastNewsList",
                &[
                    ("client", "web"),
                    ("biz", "web_724"),
                    ("fastColumn", "102"),
                    ("sortEnd", ""),
                    ("pageSize", "200"),
                    ("req_trace", "1710315450384"),
                ],
            )
            .await?;
            translate_rows(
                data["data"]["fastNewsList"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default(),
                &[
                    ("title", "标题"),
                    ("summary", "摘要"),
                    ("showTime", "发布时间"),
                    ("code", "链接"),
                ],
                false,
            )
        }
        "stock_news_global_sina" => {
            let data = fetch_json(
                "https://zhibo.sina.com.cn/api/zhibo/feed",
                &[
                    ("page", "1"),
                    ("page_size", "20"),
                    ("zhibo_id", "152"),
                    ("tag_id", "0"),
                    ("dire", "f"),
                    ("dpc", "1"),
                    ("pagesize", "20"),
                    ("type", "1"),
                ],
            )
            .await?;
            let list = data["result"]["data"]["feed"]["list"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            Value::Array(
                list.iter()
                    .map(|row| json!({"时间":row["create_time"],"内容":row["rich_text"]}))
                    .collect(),
            )
        }
        "stock_news_global_futu" => {
            let data = fetch_json(
                "https://news.futunn.com/news-site-api/main/get-flash-list",
                &[("pageSize", "50")],
            )
            .await?;
            translate_rows(
                data["data"]["data"]["news"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default(),
                &[
                    ("title", "标题"),
                    ("content", "内容"),
                    ("time", "发布时间"),
                    ("detailUrl", "链接"),
                ],
                false,
            )
        }
        "stock_news_global_ths" => {
            let data = fetch_json(
                "https://news.10jqka.com.cn/tapp/news/push/stock",
                &[("page", "1"), ("tag", ""), ("track", "website")],
            )
            .await?;
            translate_rows(
                data["data"]["list"].as_array().cloned().unwrap_or_default(),
                &[
                    ("title", "标题"),
                    ("digest", "内容"),
                    ("rtime", "发布时间"),
                    ("url", "链接"),
                ],
                false,
            )
        }
        "stock_news_global_cls" => {
            let mut query = vec![
                ("app", "CailianpressWeb"),
                ("category", ""),
                ("os", "web"),
                ("refresh_type", "1"),
                ("rn", "20"),
                ("sv", "8.4.6"),
            ];
            let last = chrono::Utc::now().timestamp().to_string();
            query.push(("last_time", &last));
            let data = fetch_json("https://www.cls.cn/v1/roll/get_roll_list", &query).await?;
            let mut list = data["data"]["roll_data"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if get("symbol", "全部") == "重点" {
                list.retain(|v| matches!(v["level"].as_str(), Some("A" | "B")));
            }
            Value::Array(list.iter().map(|row| json!({"标题":row["title"],"内容":row["content"],"发布日期":row["ctime"],"发布时间":row["ctime"]})).collect())
        }
        "stock_news_main_cx" => {
            let data = fetch_json(
                "https://cxdata.caixin.com/api/dataplus/sjtPc/news",
                &[
                    ("pageNum", "1"),
                    ("pageSize", "100"),
                    ("showLabels", "true"),
                ],
            )
            .await?;
            translate_rows(
                data["data"]["data"].as_array().cloned().unwrap_or_default(),
                &[("tag", "tag"), ("summary", "summary"), ("url", "url")],
                false,
            )
        }
        "stock_news_em" => {
            let symbol = get("symbol", "603777");
            let inner = json!({"uid":"","keyword":symbol,"type":["cmsArticleWebOld"],"client":"web","clientType":"web","clientVersion":"curr","param":{"cmsArticleWebOld":{"searchScope":"default","sort":"default","pageIndex":1,"pageSize":10,"preTag":"<em>","postTag":"</em>"}}});
            let payload = inner.to_string();
            let text = fetch_text(
                "https://search-api-web.eastmoney.com/search/jsonp",
                &[
                    ("cb", "jQuery35101792940631092459_1764599530165"),
                    ("param", &payload),
                    ("_", "1764599530176"),
                ],
            )
            .await?;
            let body = text
                .split_once('(')
                .map(|(_, b)| b.trim_end_matches(')').trim())
                .ok_or_else(|| "解析东方财富新闻 JSONP 失败".to_string())?;
            let data: Value = serde_json::from_str(body)
                .map_err(|e| format!("解析东方财富新闻 JSONP 失败: {e}"))?;
            translate_rows(
                data["result"]["cmsArticleWebOld"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default(),
                &[
                    ("date", "发布时间"),
                    ("mediaName", "文章来源"),
                    ("title", "新闻标题"),
                    ("content", "新闻内容"),
                ],
                false,
            )
        }
        "stock_profit_forecast_em" => {
            let mut query = vec![
                ("reportName", "RPT_WEB_RESPREDICT"),
                ("columns", "WEB_RESPREDICT"),
                ("pageNumber", "1"),
                ("pageSize", "500"),
                ("sortTypes", "-1"),
                ("sortColumns", "RATING_ORG_NUM"),
                ("p", "1"),
                ("pageNo", "1"),
                ("pageNum", "1"),
            ];
            let filter = format!("(INDUSTRY_BOARD=\"{}\")", get("symbol", ""));
            if !get("symbol", "").is_empty() {
                query.push(("filter", &filter));
            }
            let data = eastmoney(
                "https://datacenter-web.eastmoney.com/api/data/v1/get",
                &query,
                true,
            )
            .await?;
            translate_rows(
                data_array(&data),
                &[
                    ("SECURITY_CODE", "代码"),
                    ("SECURITY_NAME_ABBR", "名称"),
                    ("RATING_ORG_NUM", "研报数"),
                    ("BUY_ORG_NUM", "机构投资评级(近六个月)-买入"),
                    ("ADD_ORG_NUM", "机构投资评级(近六个月)-增持"),
                    ("NEUTRAL_ORG_NUM", "机构投资评级(近六个月)-中性"),
                    ("REDUCE_ORG_NUM", "机构投资评级(近六个月)-减持"),
                    ("SELL_ORG_NUM", "机构投资评级(近六个月)-卖出"),
                    ("YEAR1", "YEAR1"),
                    ("YEAR2", "YEAR2"),
                    ("YEAR3", "YEAR3"),
                    ("YEAR4", "YEAR4"),
                ],
                true,
            )
        }
        "stock_qsjy_em" => {
            let date = date_iso(get("date", "20200731"))?;
            let filter = format!("(END_DATE='{date}')");
            let data=eastmoney("https://datacenter-web.eastmoney.com/api/data/v1/get",&[
                ("sortColumns","END_DATE"),("sortTypes","-1"),("pageSize","500"),("pageNumber","1"),
                ("reportName","RPT_PERFORMANCE"),("columns","SECURITY_CODE,SECURITY_NAME_ABBR,END_DATE,NETPROFIT,NP_YOY,NP_QOQ,ACCUMPROFIT,ACCUMPROFIT_YOY,OPERATE_INCOME,OI_YOY,OI_QOQ,ACCUMOI,ACCUMOI_YOY,NET_ASSETS,NA_YOY"),
                ("source","WEB"),("client","WEB"),("filter",&filter)],false).await?;
            let cols = [
                "代码",
                "简称",
                "-",
                "当月净利润-净利润",
                "当月净利润-同比增长",
                "当月净利润-环比增长",
                "当年累计净利润-累计净利润",
                "当年累计净利润-同比增长",
                "当月营业收入-营业收入",
                "当月营业收入-环比增长",
                "当月营业收入-同比增长",
                "当年累计营业收入-累计营业收入",
                "当年累计营业收入-同比增长",
                "净资产-净资产",
                "净资产-同比增长",
            ];
            let mut result = Vec::new();
            for row in data_array(&data) {
                let vals = if let Some(a) = row.as_array() {
                    a.clone()
                } else {
                    row.as_object()
                        .map(|o| o.values().cloned().collect())
                        .unwrap_or_default()
                };
                let mut m = Map::new();
                for (idx, v) in vals.iter().enumerate() {
                    if idx < cols.len() && cols[idx] != "-" {
                        m.insert(cols[idx].into(), v.clone());
                    }
                }
                if !m.is_empty() {
                    result.push(Value::Object(m));
                }
            }
            Value::Array(result)
        }
        "stock_zdhtmx_em" => {
            let start = date_iso(get("start_date", "20200819"))?;
            let end = date_iso(get("end_date", "20230819"))?;
            let filter = format!("(DIM_RDATE>='{start}')(DIM_RDATE<='{end}')");
            let data = eastmoney(
                "https://datacenter-web.eastmoney.com/api/data/v1/get",
                &[
                    ("sortColumns", "DIM_RDATE"),
                    ("sortTypes", "-1"),
                    ("pageSize", "500"),
                    ("pageNumber", "1"),
                    ("columns", "ALL"),
                    ("token", "894050c76af8597a853f5b408b759f5d"),
                    ("reportName", "RPTA_WEB_ZDHT_LIST"),
                    ("filter", &filter),
                ],
                true,
            )
            .await?;
            translate_rows(
                data_array(&data),
                &[
                    ("SECURITYCODE", "股票代码"),
                    ("SECURITYSHORTNAME", "股票简称"),
                    ("SIGNATORY", "签署主体"),
                    ("SIGNATORYRELNAME", "签署主体-与上市公司关系"),
                    ("COUNTERPARTY", "其他签署方"),
                    ("COUNTERPARTYRELNAME", "其他签署方-与上市公司关系"),
                    ("CONTRACTTYPENAME", "合同类型"),
                    ("CONTRACTNAME", "合同名称"),
                    ("AMOUNTS", "合同金额"),
                    ("SNDYYSR", "上年度营业收入"),
                    ("ZSNDYYSRBL", "占上年度营业收入比例"),
                    ("OPERATEREVE", "最新财务报表的营业收入"),
                    ("SIGNDATE", "签署日期"),
                    ("DIM_RDATE", "公告日期"),
                ],
                true,
            )
        }
        "stock_research_report_em" => {
            let symbol = get("symbol", "000001");
            let current = chrono::Utc::now().year();
            let mut query = vec![
                ("industryCode", "*".to_string()),
                ("pageSize", "5000".into()),
                ("industry", "*".into()),
                ("rating", "*".into()),
                ("ratingChange", "*".into()),
                ("beginTime", "2000-01-01".into()),
                ("endTime", format!("{}-01-01", current + 1)),
                ("pageNo", "1".into()),
                ("fields", "".into()),
                ("qType", "0".into()),
                ("orgCode", "".into()),
                ("code", symbol.to_string()),
                ("rcode", "".into()),
                ("p", "1".into()),
                ("pageNum", "1".into()),
                ("pageNumber", "1".into()),
            ];
            let url = "https://reportapi.eastmoney.com/report/list";
            let first = fetch_query_owned(url, &query).await?;
            let pages = first["TotalPage"].as_u64().unwrap_or(1).clamp(1, 1000);
            let current = first["currentYear"].as_i64().unwrap_or(current as i64) as i32;
            let mut reports = first["data"].as_array().cloned().unwrap_or_default();
            for page in 2..=pages {
                for key in ["pageNo", "p", "pageNum", "pageNumber"] {
                    if let Some((_, value)) = query.iter_mut().find(|(k, _)| *k == key) {
                        *value = page.to_string();
                    }
                }
                let part = fetch_query_owned(url, &query).await?;
                reports.extend(part["data"].as_array().cloned().unwrap_or_default());
            }
            Value::Array(
                reports
                    .iter()
                    .enumerate()
                    .map(|(i, row)| {
                        json!({
                            "序号":i+1, "股票代码":row["stockCode"], "股票简称":row["stockName"],
                            "报告名称":row["title"], "东财评级":row["emRatingName"], "机构":row["orgSName"],
                            "近一月个股研报数":row["count"],
                            format!("{current}-盈利预测-收益"):row["predictThisYearEps"],
                            format!("{current}-盈利预测-市盈率"):row["predictThisYearPe"],
                            format!("{}-盈利预测-收益",current+1):row["predictNextYearEps"],
                            format!("{}-盈利预测-市盈率",current+1):row["predictNextYearPe"],
                            format!("{}-盈利预测-收益",current+2):row["predictNextTwoYearEps"],
                            format!("{}-盈利预测-市盈率",current+2):row["predictNextTwoYearPe"],
                            "行业":row["indvInduName"], "日期":row["publishDate"],
                            "报告PDF链接":format!("https://pdf.dfcfw.com/pdf/H3_{}_1.pdf",row["infoCode"].as_str().unwrap_or(""))
                        })
                    })
                    .collect(),
            )
        }
        "stock_target_price_js" => {
            let data = fetch_json(
                "https://calendar-api.ushknews.com/getWebTargetPriceList",
                &[("limit", "20"), ("category", get("symbol", "us"))],
            )
            .await?;
            translate_rows(
                data["data"]["list"].as_array().cloned().unwrap_or_default(),
                &[
                    ("pub_time", "日期"),
                    ("name", "个股名称"),
                    ("latest_rating", "评级"),
                    ("previous_target_price", "先前目标价"),
                    ("latest_target_price", "最新目标价"),
                    ("institution", "机构名称"),
                ],
                false,
            )
        }
        "stock_notice_report" | "stock_individual_notice_report" => {
            let (symbol, security, begin, end) = if function == "stock_notice_report" {
                let d = date_iso(get("date", "20261113"))?;
                (get("symbol", "全部"), None, Some(d.clone()), Some(d))
            } else {
                (
                    get("indicator", "全部"),
                    Some(get("symbol", "300237")),
                    params.get("start_date").cloned(),
                    params.get("end_date").cloned(),
                )
            };
            notice_rows(symbol, security, begin.as_deref(), end.as_deref()).await?
        }
        "stock_share_hold_change_sse" => sse_rows(get("symbol", "600000")).await?,
        "stock_share_hold_change_szse" => szse_rows(get("symbol", "全部")).await?,
        "stock_share_hold_change_bse" => bse_rows(get("symbol", "430489")).await?,
        "stock_hold_management_detail_em" => {
            let data = eastmoney(
                "https://datacenter-web.eastmoney.com/api/data/v1/get",
                &[
                    ("reportName", "RPT_EXECUTIVE_HOLD_DETAILS"),
                    ("columns", "ALL"),
                    ("quoteColumns", ""),
                    ("filter", ""),
                    ("pageNumber", "1"),
                    ("pageSize", "5000"),
                    ("sortTypes", "-1,1,1"),
                    ("sortColumns", "CHANGE_DATE,SECURITY_CODE,PERSON_NAME"),
                    ("source", "WEB"),
                    ("client", "WEB"),
                    ("p", "1"),
                    ("pageNo", "1"),
                    ("pageNum", "1"),
                ],
                true,
            )
            .await?;
            translate_rows(
                data_array(&data),
                &[
                    ("CHANGE_DATE", "日期"),
                    ("SECURITY_CODE", "代码"),
                    ("SECURITY_NAME", "名称"),
                    ("PERSON_NAME", "变动人"),
                    ("CHANGE_SHARES", "变动股数"),
                    ("AVERAGE_PRICE", "成交均价"),
                    ("CHANGE_AMOUNT", "变动金额"),
                    ("CHANGE_REASON", "变动原因"),
                    ("CHANGE_RATIO", "变动比例"),
                    ("CHANGE_AFTER_HOLDNUM", "变动后持股数"),
                    ("HOLD_TYPE", "持股种类"),
                    ("DSE_PERSON_NAME", "董监高人员姓名"),
                    ("POSITION_NAME", "职务"),
                    ("PERSON_DSE_RELATION", "变动人与董监高的关系"),
                    ("BEGIN_HOLD_NUM", "开始时持有"),
                    ("END_HOLD_NUM", "结束后持有"),
                ],
                false,
            )
        }
        "stock_hold_management_person_em" => {
            let symbol = get("symbol", "001308");
            let name = get("name", "吴远");
            let filter = format!("(SECURITY_CODE=\"{symbol}\")(PERSON_NAME=\"{name}\")");
            let data = eastmoney(
                "https://datacenter-web.eastmoney.com/api/data/v1/get",
                &[
                    ("reportName", "RPT_EXECUTIVE_HOLD_DETAILS"),
                    ("columns", "ALL"),
                    ("quoteColumns", ""),
                    ("filter", &filter),
                    ("pageNumber", "1"),
                    ("pageSize", "5000"),
                    ("sortTypes", "-1,1,1"),
                    ("sortColumns", "CHANGE_DATE,SECURITY_CODE,PERSON_NAME"),
                    ("source", "WEB"),
                    ("client", "WEB"),
                ],
                false,
            )
            .await?;
            translate_rows(
                data_array(&data),
                &[
                    ("CHANGE_DATE", "日期"),
                    ("SECURITY_CODE", "代码"),
                    ("SECURITY_NAME", "名称"),
                    ("PERSON_NAME", "变动人"),
                    ("CHANGE_SHARES", "变动股数"),
                    ("AVERAGE_PRICE", "成交均价"),
                    ("CHANGE_AMOUNT", "变动金额"),
                    ("CHANGE_REASON", "变动原因"),
                    ("CHANGE_RATIO", "变动比例"),
                    ("CHANGE_AFTER_HOLDNUM", "变动后持股数"),
                    ("HOLD_TYPE", "持股种类"),
                    ("DSE_PERSON_NAME", "董监高人员姓名"),
                    ("POSITION_NAME", "职务"),
                    ("PERSON_DSE_RELATION", "变动人与董监高的关系"),
                    ("BEGIN_HOLD_NUM", "开始时持有"),
                    ("END_HOLD_NUM", "结束后持有"),
                ],
                false,
            )
        }
        "stock_industry_clf_hist_sw" => sw_industry().await?,
        "stock_institute_recommend" => sina_recommend(get("symbol", "最新投资评级")).await?,
        "stock_institute_recommend_detail" => {
            sina_recommend_detail(get("symbol", "000001")).await?
        }
        "stock_profit_forecast_ths" => {
            ths_profit(
                get("symbol", "600519"),
                get("indicator", "预测年报每股收益"),
            )
            .await?
        }
        "stock_hk_profit_forecast_et" => {
            et_profit(get("symbol", "09999"), get("indicator", "盈利预测概览")).await?
        }
        _ => return Ok(None),
    };
    Ok(Some(rows))
}

use serde_json::json;
trait RowsPipe {
    fn pipe_rows(self, source: &[&str], target: &[&str]) -> Value;
}
impl RowsPipe for Value {
    fn pipe_rows(self, source: &[&str], target: &[&str]) -> Value {
        let arr = self.as_array().cloned().unwrap_or_default();
        let mut out = Vec::new();
        for row in arr {
            let vals = if let Some(a) = row.as_array() {
                a.clone()
            } else if let Some(o) = row.as_object() {
                source
                    .iter()
                    .map(|k| o.get(*k).cloned().unwrap_or(Value::Null))
                    .collect()
            } else {
                Vec::new()
            };
            let mut m = Map::new();
            for (idx, name) in target.iter().enumerate() {
                if let Some(source_idx) = source.iter().position(|v| *v == *name) {
                    if let Some(v) = vals.get(source_idx) {
                        m.insert((*name).into(), v.clone());
                    }
                } else if let Some(v) = target
                    .iter()
                    .position(|x| *x == *name)
                    .and_then(|_| vals.get(idx))
                {
                    m.insert((*name).into(), v.clone());
                }
            }
            if !m.is_empty() {
                out.push(Value::Object(m));
            }
        }
        Value::Array(out)
    }
}

fn data_array(data: &Value) -> Vec<Value> {
    for path in [
        &["result", "data"][..],
        &["records"][..],
        &["data"][..],
        &["result", "records"][..],
    ] {
        let mut v = data;
        for key in path {
            v = &v[*key];
        }
        if let Some(a) = v.as_array() {
            return a.clone();
        }
    }
    Vec::new()
}
fn translate_rows(rows: Vec<Value>, aliases: &[(&str, &str)], index: bool) -> Value {
    Value::Array(
        rows.iter()
            .enumerate()
            .map(|(i, row)| {
                let mut m = Map::new();
                if let Some(obj) = row.as_object() {
                    for (from, to) in aliases {
                        if let Some(v) = obj.get(*from) {
                            m.insert((*to).into(), v.clone());
                        }
                    }
                }
                if index {
                    m.insert("序号".into(), json!(i + 1));
                }
                Value::Object(m)
            })
            .collect(),
    )
}
async fn fetch_json(url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let response = reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|e| format!("请求 {url} 失败: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("请求 {url} 返回 HTTP {status}"));
    }
    response
        .json()
        .await
        .map_err(|e| format!("解析 {url} JSON 失败: {e}"))
}
async fn eastmoney(url: &str, query: &[(&str, &str)], _paginate: bool) -> Result<Value, String> {
    let first = fetch_json(url, query).await?;
    if !_paginate {
        return Ok(first);
    }
    let pages = first["result"]["pages"].as_u64().unwrap_or(1).min(1000);
    if pages <= 1 {
        return Ok(first);
    }
    let mut all = data_array(&first);
    for page in 2..=pages {
        let mut q = query
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<Vec<_>>();
        for key in ["pageNumber", "p", "pageNo", "pageNum"] {
            if let Some((_, value)) = q.iter_mut().find(|(k, _)| k == key) {
                *value = page.to_string();
            }
        }
        let refs = q
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect::<Vec<_>>();
        let next = fetch_json(url, &refs).await?;
        all.extend(data_array(&next));
    }
    let mut combined = first;
    combined["result"]["data"] = Value::Array(all);
    Ok(combined)
}
fn date_iso(date: &str) -> Result<String, String> {
    if date.len() != 8 || !date.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("日期须为 YYYYMMDD: {date}"));
    }
    Ok(format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..]))
}
fn market_code(symbol: &str) -> Result<&'static str, String> {
    match symbol {
        "全部" => Ok(""),
        "深市主板" => Ok("012002"),
        "沪市" => Ok("012001"),
        "创业板" => Ok("012015"),
        "科创板" => Ok("012029"),
        "北交所" => Ok("012046"),
        s => Err(format!("未知 symbol: {s}")),
    }
}
fn last_year_range() -> (String, String) {
    let today = chrono::Local::now().date_naive();
    (
        today
            .with_year(today.year() - 1)
            .unwrap_or(today)
            .format("%Y-%m-%d")
            .to_string(),
        today.format("%Y-%m-%d").to_string(),
    )
}
use chrono::Datelike;

async fn fetch_text(url: &str, query: &[(&str, &str)]) -> Result<String, String> {
    let response = reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|e| format!("请求 {url} 失败: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("请求 {url} 返回 HTTP {status}"));
    }
    response
        .text()
        .await
        .map_err(|e| format!("读取 {url} 响应失败: {e}"))
}

async fn cninfo(endpoint: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let url = format!("https://webapi.cninfo.com.cn/api/sysapi/{endpoint}");
    let client = reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| e.to_string())?;
    let method = if endpoint == "p_sysapi1033" || endpoint == "p_sysapi1029" {
        reqwest::Method::GET
    } else {
        reqwest::Method::POST
    };
    let response = client
        .request(method, &url)
        .header("Accept", "*/*")
        .header("Accept-Enckey", encrypted_timestamp_key()?)
        .header("Origin", "https://webapi.cninfo.com.cn")
        .header("Referer", "https://webapi.cninfo.com.cn/")
        .header("X-Requested-With", "XMLHttpRequest")
        .query(query)
        .send()
        .await
        .map_err(|e| format!("请求巨潮资讯接口失败: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("巨潮资讯接口 HTTP {status}"));
    }
    let data: Value = response
        .json()
        .await
        .map_err(|e| format!("解析巨潮资讯 JSON 失败: {e}"))?;
    if data["resultcode"].as_i64().is_some_and(|n| n != 200) {
        return Err(format!(
            "巨潮资讯返回错误: {}",
            data["resultmsg"].as_str().unwrap_or("未知错误")
        ));
    }
    data["records"]
        .as_array()
        .cloned()
        .map(Value::Array)
        .ok_or_else(|| "巨潮资讯响应缺少 records".into())
}

fn encrypted_timestamp_key() -> Result<String, String> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs()
        .to_string();
    let mut bytes = timestamp.into_bytes();
    let pad = 16 - bytes.len() % 16;
    bytes.extend(std::iter::repeat(pad as u8).take(pad));
    const KEY: [u8; 16] = *b"1234567887654321";
    let mut previous = KEY;
    let mut cipher = Vec::new();
    for chunk in bytes.chunks_exact(16) {
        let mut block: [u8; 16] = chunk.try_into().map_err(|_| "invalid AES block")?;
        for i in 0..16 {
            block[i] ^= previous[i];
        }
        aes_encrypt(&mut block, &KEY);
        cipher.extend_from_slice(&block);
        previous = block;
    }
    Ok(base64(&cipher))
}

fn aes_encrypt(state: &mut [u8; 16], key: &[u8; 16]) {
    const S: [u8; 256] = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab,
        0x76, 0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4,
        0x72, 0xc0, 0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71,
        0xd8, 0x31, 0x15, 0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2,
        0xeb, 0x27, 0xb2, 0x75, 0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6,
        0xb3, 0x29, 0xe3, 0x2f, 0x84, 0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb,
        0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf, 0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45,
        0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8, 0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5,
        0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2, 0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44,
        0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73, 0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a,
        0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb, 0xe0, 0x32, 0x3a, 0x0a, 0x49,
        0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79, 0xe7, 0xc8, 0x37, 0x6d,
        0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08, 0xba, 0x78, 0x25,
        0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a, 0x70, 0x3e,
        0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e, 0xe1,
        0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
        0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb,
        0x16,
    ];
    const RC: [u8; 10] = [1, 2, 4, 8, 16, 32, 64, 128, 27, 54];
    let mut keys = [0u8; 176];
    keys[..16].copy_from_slice(key);
    for i in (16..176).step_by(4) {
        let mut t = [keys[i - 4], keys[i - 3], keys[i - 2], keys[i - 1]];
        if i % 16 == 0 {
            t.rotate_left(1);
            for b in &mut t {
                *b = S[*b as usize];
            }
            t[0] ^= RC[i / 16 - 1];
        }
        for j in 0..4 {
            keys[i + j] = keys[i + j - 16] ^ t[j];
        }
    }
    add_key(state, &keys[..16]);
    for round in 1..10 {
        for b in state.iter_mut() {
            *b = S[*b as usize];
        }
        shift_rows(state);
        mix_cols(state);
        add_key(state, &keys[round * 16..round * 16 + 16]);
    }
    for b in state.iter_mut() {
        *b = S[*b as usize];
    }
    shift_rows(state);
    add_key(state, &keys[160..176]);
}
fn add_key(s: &mut [u8; 16], k: &[u8]) {
    for (i, b) in s.iter_mut().enumerate() {
        *b ^= k[i];
    }
}
fn shift_rows(s: &mut [u8; 16]) {
    let old = *s;
    for row in 0..4 {
        for col in 0..4 {
            s[row + 4 * col] = old[row + 4 * ((col + row) % 4)];
        }
    }
}
fn mix_cols(s: &mut [u8; 16]) {
    for c in s.chunks_exact_mut(4) {
        let (a, b, d, e) = (c[0], c[1], c[2], c[3]);
        let x = |v: u8| (v << 1) ^ if v & 128 == 0 { 0 } else { 0x1b };
        c[0] = x(a) ^ (x(b) ^ b) ^ d ^ e;
        c[1] = a ^ x(b) ^ (x(d) ^ d) ^ e;
        c[2] = a ^ b ^ x(d) ^ (x(e) ^ e);
        c[3] = (x(a) ^ a) ^ b ^ d ^ x(e);
    }
}
fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let (a, b, d) = (
            c[0] as u32,
            c.get(1).copied().unwrap_or(0) as u32,
            c.get(2).copied().unwrap_or(0) as u32,
        );
        let x = a << 16 | b << 8 | d;
        out.push(A[((x >> 18) & 63) as usize] as char);
        out.push(A[((x >> 12) & 63) as usize] as char);
        out.push(if c.len() > 1 {
            A[((x >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            A[(x & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

async fn notice_rows(
    symbol: &str,
    security: Option<&str>,
    begin: Option<&str>,
    end: Option<&str>,
) -> Result<Value, String> {
    let f_node = match symbol {
        "全部" => "0",
        "财务报告" => "1",
        "融资公告" => "2",
        "风险提示" => "3",
        "信息变更" => "4",
        "重大事项" => "5",
        "资产重组" => "6",
        "持股变动" => "7",
        s => return Err(format!("未知公告类型: {s}")),
    };
    let mut q = vec![
        ("sr", "-1".to_string()),
        ("page_size", "100".into()),
        ("page_index", "1".into()),
        ("ann_type", "A".into()),
        ("client_source", "web".into()),
        ("f_node", f_node.into()),
        ("s_node", "0".into()),
    ];
    if let Some(s) = security {
        q.push(("stock_list", s.into()));
    }
    if let Some(s) = begin {
        q.push(("begin_time", s.into()));
    }
    if let Some(s) = end {
        q.push(("end_time", s.into()));
    }
    let url = "https://np-anotice-stock.eastmoney.com/api/security/ann";
    let mut out = Vec::new();
    let first = fetch_query_owned(url, &q).await?;
    let pages = (first["data"]["total_hits"].as_u64().unwrap_or(0) + 99) / 100;
    let pages = pages.max(1).min(1000);
    for page in 1..=pages {
        if page > 1 {
            if let Some((_, v)) = q.iter_mut().find(|(k, _)| *k == "page_index") {
                *v = page.to_string();
            }
        }
        let data = if page == 1 {
            first.clone()
        } else {
            fetch_query_owned(url, &q).await?
        };
        for row in data["data"]["list"].as_array().into_iter().flatten() {
            let code = row["codes"]
                .as_array()
                .and_then(|a| {
                    a.iter()
                        .find(|c| c["ann_type"].as_str().unwrap_or("").starts_with('A'))
                        .or_else(|| a.first())
                })
                .cloned()
                .unwrap_or(Value::Null);
            let col = row["columns"]
                .as_array()
                .and_then(|a| a.first())
                .cloned()
                .unwrap_or(Value::Null);
            let codeval = code["stock_code"].as_str().unwrap_or("");
            let art = row["art_code"].as_str().unwrap_or("");
            out.push(json!({"代码":codeval,"名称":code["short_name"],"公告标题":row["title"],"公告类型":col["column_name"],"公告日期":row["notice_date"],"网址":format!("https://data.eastmoney.com/notices/detail/{codeval}/{art}.html")}));
        }
    }
    Ok(Value::Array(out))
}
async fn fetch_query_owned(url: &str, q: &[(&str, String)]) -> Result<Value, String> {
    let refs = q.iter().map(|(k, v)| (*k, v.as_str())).collect::<Vec<_>>();
    fetch_json(url, &refs).await
}

async fn sse_rows(symbol: &str) -> Result<Value, String> {
    let url = "https://query.sse.com.cn/commonQuery.do";
    let mut q = vec![
        ("isPagination", "true".to_string()),
        ("pageHelp.pageSize", "100".into()),
        ("pageHelp.pageNo", "1".into()),
        ("pageHelp.beginPage", "1".into()),
        ("pageHelp.cacheSize", "1".into()),
        ("pageHelp.endPage", "1".into()),
        ("sqlId", "COMMON_SSE_XXPL_CXJL_SSGSGFBDQK_S".into()),
        (
            "COMPANY_CODE",
            if symbol == "全部" {
                "".into()
            } else {
                symbol.into()
            },
        ),
        ("NAME", "".into()),
        ("BEGIN_DATE", "1990-01-01".into()),
        ("END_DATE", "2050-01-01".into()),
        ("BOARDTYPE", "".into()),
    ];
    let first = fetch_query_owned(url, &q).await?;
    let pages = first["pageHelp"]["pageCount"]
        .as_u64()
        .unwrap_or(1)
        .clamp(1, 1000);
    let mut out = Vec::new();
    for p in 1..=pages {
        if p > 1 {
            for k in ["pageHelp.pageNo", "pageHelp.beginPage", "pageHelp.endPage"] {
                if let Some((_, v)) = q.iter_mut().find(|(key, _)| *key == k) {
                    *v = p.to_string();
                }
            }
        }
        let data = if p == 1 {
            first.clone()
        } else {
            fetch_query_owned(url, &q).await?
        };
        for r in data["result"].as_array().into_iter().flatten() {
            out.push(json!({"公司代码":r["COMPANY_CODE"],"公司名称":r["COMPANY_ABBR"],"姓名":r["NAME"],"职务":r["DUTY"],"股票种类":r["STOCK_TYPE"],"货币种类":r["CURRENCY_TYPE"],"本次变动前持股数":r["CURRENT_NUM"],"变动数":r["CHANGE_NUM"],"本次变动平均价格":r["CURRENT_AVG_PRICE"],"变动后持股数":r["HOLDSTOCK_NUM"],"变动原因":r["CHANGE_REASON"],"变动日期":r["CHANGE_DATE"],"填报日期":r["FORM_DATE"]}));
        }
    }
    Ok(Value::Array(out))
}
async fn szse_rows(symbol: &str) -> Result<Value, String> {
    let mut q = vec![
        ("SHOWTYPE", "JSON".to_string()),
        ("CATALOGID", "1801_cxda".into()),
        ("TABKEY", "tab1".into()),
        ("PAGENO", "1".into()),
        ("random", "0.7874198771222201".into()),
    ];
    if symbol != "全部" {
        q.push(("txtDMorJC", symbol.into()));
    }
    let url = "https://www.szse.cn/api/report/ShowReport/data";
    let first = fetch_query_owned(url, &q).await?;
    let pages = first[0]["metadata"]["pagecount"]
        .as_u64()
        .unwrap_or(1)
        .clamp(1, 1000);
    let mut out = Vec::new();
    for p in 1..=pages {
        if p > 1 {
            if let Some((_, v)) = q.iter_mut().find(|(k, _)| *k == "PAGENO") {
                *v = p.to_string();
            }
        }
        let data = if p == 1 {
            first.clone()
        } else {
            fetch_query_owned(url, &q).await?
        };
        for r in data[0]["data"].as_array().into_iter().flatten() {
            out.push(json!({"证券代码":r["zqdm"],"证券简称":r["zqjc"],"董监高姓名":r["ggxm"],"变动日期":r["jyrq"],"变动股份数量":r["bdgs"],"成交均价":r["bdjj"],"变动原因":r["bdyy"],"变动比例":r["cgbdbl"],"当日结存股数":r["cgzs"],"股份变动人姓名":r["gdxm"],"职务":r["zw"],"变动人与董监高的关系":r["gxlb"]}));
        }
    }
    Ok(Value::Array(out))
}
async fn bse_rows(symbol: &str) -> Result<Value, String> {
    let mut q = vec![
        ("page", "0".to_string()),
        ("startTime", "".into()),
        ("endTime", "".into()),
        (
            "stockCode",
            if symbol == "全部" {
                "".into()
            } else {
                symbol.into()
            },
        ),
        ("djgName", "".into()),
        ("ssgs", "1".into()),
        (
            "sortfield",
            "bean.change_date desc, bean.stock_code asc, bean.change_amount desc, bean.price"
                .into(),
        ),
        ("sorttype", "desc".into()),
    ];
    let url = "https://www.bse.cn/djgCgbdController/getDjgCgbdList.do";
    let text = fetch_text_owned(url, &q).await?;
    let first = parse_jsonp(&text)?;
    let pages = first[0]["result"]["totalPages"]
        .as_u64()
        .unwrap_or(0)
        .min(1000);
    let mut out = Vec::new();
    for p in 0..pages {
        if p > 0 {
            if let Some((_, v)) = q.iter_mut().find(|(k, _)| *k == "page") {
                *v = p.to_string();
            }
        }
        let data = if p == 0 {
            first.clone()
        } else {
            parse_jsonp(&fetch_text_owned(url, &q).await?)?
        };
        for r in data[0]["result"]["content"]
            .as_array()
            .into_iter()
            .flatten()
        {
            out.push(json!({"代码":r["stockCode"],"简称":r["stockName"],"姓名":r["djgName"],"职务":r["duty"],"变动日期":r["changeDate"],"变动股数":r["changeAmount"],"变动前持股数":r["preAmount"],"变动后持股数":r["newAmount"],"变动均价":r["price"],"变动原因":r["reason"]}));
        }
    }
    Ok(Value::Array(out))
}
fn parse_jsonp(text: &str) -> Result<Value, String> {
    let body = text
        .trim()
        .trim_start_matches("null(")
        .trim_end_matches(')')
        .trim();
    serde_json::from_str(body).map_err(|e| format!("解析 JSONP 失败: {e}"))
}
async fn fetch_text_owned(url: &str, q: &[(&str, String)]) -> Result<String, String> {
    let refs = q.iter().map(|(k, v)| (*k, v.as_str())).collect::<Vec<_>>();
    fetch_text(url, &refs).await
}
async fn sw_industry() -> Result<Value, String> {
    use calamine::Reader;
    let bytes = reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| e.to_string())?
        .get("https://www.swsresearch.com/swindex/pdf/SwClass2021/StockClassifyUse_stock.xls")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let mut wb = calamine::open_workbook_auto_from_rs(std::io::Cursor::new(bytes))
        .map_err(|e| format!("解析申万行业表失败: {e}"))?;
    let range = wb
        .worksheet_range_at(0)
        .ok_or("申万行业表为空")?
        .map_err(|e| e.to_string())?;
    let mut it = range.rows();
    let headers = it
        .next()
        .ok_or("申万行业表缺少表头")?
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    let mut out = Vec::new();
    for row in it {
        let mut m = Map::new();
        for (i, key) in headers.iter().enumerate() {
            let target = match key.as_str() {
                "股票代码" => "symbol",
                "计入日期" => "start_date",
                "行业代码" => "industry_code",
                "更新日期" => "update_time",
                _ => key,
            };
            if let Some(value) = row.get(i) {
                m.insert(target.into(), Value::String(value.to_string()));
            }
        }
        out.push(Value::Object(m));
    }
    Ok(Value::Array(out))
}
async fn sina_recommend(symbol: &str) -> Result<Value, String> {
    let root = "http://stock.finance.sina.com.cn/stock/go.php/vIR_RatingNewest/index.phtml";
    let html = fetch_text(root, &[("num", "40"), ("p", "1")]).await?;
    let doc = scraper::Html::parse_document(&html);
    let links = scraper::Selector::parse("#leftMenu dd li a").map_err(|e| e.to_string())?;
    let mut url = None;
    for a in doc.select(&links) {
        if a.text().collect::<String>().trim() == symbol {
            if let Some(href) = a.value().attr("href") {
                url = Some(
                    reqwest::Url::parse(root)
                        .and_then(|u| u.join(href))
                        .map_err(|e| e.to_string())?
                        .to_string(),
                );
                break;
            }
        }
    }
    let url = url.ok_or_else(|| format!("新浪推荐页未提供 {symbol}"))?;
    let html = fetch_text(&url, &[("num", "10000"), ("p", "1")]).await?;
    html_table(&html, 0)
}
async fn sina_recommend_detail(symbol: &str) -> Result<Value, String> {
    let url =
        format!("http://stock.finance.sina.com.cn/stock/go.php/vIR_StockSearch/key/{symbol}.phtml");
    let html = fetch_text(&url, &[("num", "5000"), ("p", "1")]).await?;
    html_table(&html, 0)
}
async fn ths_profit(symbol: &str, indicator: &str) -> Result<Value, String> {
    let url = format!("https://basic.10jqka.com.cn/new/{symbol}/worth.html");
    let text = fetch_text(&url, &[]).await?;
    let idx = match indicator {
        "预测年报每股收益" => 0,
        "预测年报净利润" => 1,
        "业绩预测详表-机构" => 2,
        "业绩预测详表-详细指标预测" => 3,
        s => return Err(format!("未知 indicator: {s}")),
    };
    html_table(&text, idx)
}
async fn et_profit(symbol: &str, indicator: &str) -> Result<Value, String> {
    let code = symbol
        .parse::<u32>()
        .map_err(|_| format!("无效港股代码: {symbol}"))?;
    let url = "https://www.etnet.com.hk/www/sc/stocks/realtime/quote_profit.php";
    let text = fetch_text(url, &[("code", &code.to_string())]).await?;
    let idx = match indicator {
        "评级总览" => 0,
        "去年度业绩表现" => 2,
        "综合盈利预测" => 3,
        "盈利预测概览" => 4,
        s => return Err(format!("未知 indicator: {s}")),
    };
    html_table(&text, idx)
}
fn html_table(html: &str, index: usize) -> Result<Value, String> {
    let doc = scraper::Html::parse_document(html);
    let table_sel = scraper::Selector::parse("table").map_err(|e| e.to_string())?;
    let tables = doc.select(&table_sel).collect::<Vec<_>>();
    if tables.get(index).is_none() {
        return Err(format!("页面缺少第 {} 个表格", index + 1));
    }
    let row_sel = scraper::Selector::parse("tr").map_err(|e| e.to_string())?;
    let cell_sel = scraper::Selector::parse("th, td").map_err(|e| e.to_string())?;
    let data = tables
        .get(index)
        .into_iter()
        .flat_map(|t| t.select(&row_sel))
        .map(|row| {
            row.select(&cell_sel)
                .map(|cell| {
                    cell.text()
                        .collect::<String>()
                        .replace('\u{a0}', " ")
                        .trim()
                        .to_string()
                })
                .collect::<Vec<_>>()
        })
        .filter(|row: &Vec<String>| !row.is_empty())
        .collect::<Vec<_>>();
    let headers = data.first().cloned().ok_or("HTML 表格为空")?;
    let mut out = Vec::new();
    for row in data.iter().skip(1) {
        if row.len() == headers.len() {
            let mut m = Map::new();
            for (key, value) in headers.iter().zip(row) {
                m.insert(key.clone(), Value::String(value.clone()));
            }
            out.push(Value::Object(m));
        }
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::{aes_encrypt, date_iso, html_table, RowsPipe, Value};
    use serde_json::json;

    #[test]
    fn normalizes_query_dates_and_rejects_malformed_input() {
        assert_eq!(date_iso("20261230").unwrap(), "2026-12-30");
        assert!(date_iso("2026-12-30").is_err());
    }

    #[test]
    fn projects_positional_cninfo_records_into_requested_columns() {
        let rows = Value::Array(vec![json!([
            "解押数量",
            "公司",
            "2026-01-02",
            "事项",
            "机构",
            "股东",
            "000001",
            "0.1",
            "0.2",
            "100"
        ])]);
        let result = rows.pipe_rows(
            &[
                "质押解除数量",
                "股票简称",
                "公告日期",
                "质押事项",
                "质权人",
                "出质人",
                "股票代码",
                "占总股本比例",
                "累计质押占总股本比例",
                "质押数量",
            ],
            &[
                "股票代码",
                "股票简称",
                "公告日期",
                "出质人",
                "质权人",
                "质押数量",
                "占总股本比例",
                "质押解除数量",
                "质押事项",
                "累计质押占总股本比例",
            ],
        );
        assert_eq!(result[0]["股票代码"], "000001");
        assert_eq!(result[0]["出质人"], "股东");
        assert_eq!(result[0]["质押数量"], "100");
    }

    #[test]
    fn parses_html_table_headers_and_rows() {
        let result = html_table("<table><tr><th>代码</th><th>名称</th></tr><tr><td>000001</td><td>平安银行</td></tr></table>", 0).unwrap();
        assert_eq!(result[0]["代码"], "000001");
        assert_eq!(result[0]["名称"], "平安银行");
    }

    #[test]
    fn aes_block_matches_standard_aes128_vector() {
        let key = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let mut block = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        aes_encrypt(&mut block, &key);
        assert_eq!(
            block,
            [
                0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
                0xc5, 0x5a
            ]
        );
    }
}
