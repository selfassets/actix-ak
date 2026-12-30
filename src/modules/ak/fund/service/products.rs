//! 基金products相关数据服务

use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::Value;
use std::collections::HashMap;

/// 东方财富 - ETF 实时行情
pub async fn fund_etf_spot_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://push2delay.eastmoney.com/api/qt/clist/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("pn", "1"),
            ("pz", "2000"),
            ("po", "1"),
            ("np", "1"),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fid", "f12"),
            ("fs", "b:MK0021,b:MK0022,b:MK0023,b:MK0024,b:MK0827"),
            (
                "fields",
                "f12,f14,f2,f4,f3,f5,f6,f7,f17,f15,f16,f18,f8,f441,f402",
            ),
        ])
        .send()
        .await
        .map_err(|e| format!("请求东财 ETF 实时行情失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口报错: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"]["diff"]
        .as_array()
        .ok_or("缺失 data.diff 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "f12" => "代码",
                    "f14" => "名称",
                    "f2" => "最新价",
                    "f4" => "涨跌额",
                    "f3" => "涨跌幅",
                    "f5" => "成交量",
                    "f6" => "成交额",
                    "f7" => "振幅",
                    "f17" => "开盘价",
                    "f15" => "最高价",
                    "f16" => "最低价",
                    "f18" => "昨收",
                    "f8" => "换手率",
                    "f441" => "IOPV实时估值",
                    "f402" => "基金折价率",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 东方财富 - LOF 实时行情
pub async fn fund_lof_spot_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://88.push2.eastmoney.com/api/qt/clist/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("pn", "1"),
            ("pz", "2000"),
            ("po", "1"),
            ("np", "1"),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fid", "f3"),
            ("fs", "b:MK0404,b:MK0405,b:MK0406,b:MK0407"),
            (
                "fields",
                "f1,f2,f3,f4,f5,f6,f7,f8,f12,f13,f14,f15,f16,f17,f18,f20,f21",
            ),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 LOF 行情失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("LOF 行情接口错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"]["diff"]
        .as_array()
        .ok_or("缺失 data.diff 字段")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "f12" => "代码",
                    "f14" => "名称",
                    "f2" => "最新价",
                    "f4" => "涨跌额",
                    "f3" => "涨跌幅",
                    "f5" => "成交量",
                    "f6" => "成交额",
                    "f17" => "开盘价",
                    "f15" => "最高价",
                    "f16" => "最低价",
                    "f18" => "昨收",
                    "f8" => "换手率",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 新浪财经 - 封闭式基金规模
pub async fn fund_scale_close_sina() -> Result<Vec<MacroItem>, String> {
    let url = "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("page", "1"),
            ("num", "500"),
            ("sort", "symbol"),
            ("asc", "1"),
            ("node", "close_fund"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求新浪封闭式基金规模失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("新浪接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val.as_array().ok_or("缺失 json 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "symbol" => "基金代码",
                    "name" => "基金简称",
                    "trade" => "最新价",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 东方财富 - 基金公司管理规模排名
pub async fn fund_aum_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Company/home/gspmlist?fundType=0";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求基金公司规模失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table tr").unwrap();
    let cell_selector = scraper::Selector::parse("td, th").unwrap();

    let mut is_header = true;
    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if is_header || cells.is_empty() {
            is_header = false;
            continue;
        }

        if cells.len() >= 6 {
            let mut data = HashMap::new();
            data.insert("序号".to_string(), Value::String(cells[0].clone()));
            data.insert("基金公司".to_string(), Value::String(cells[1].clone()));
            data.insert("成立时间".to_string(), Value::String(cells[2].clone()));
            data.insert("全部管理规模".to_string(), Value::String(cells[3].clone()));
            data.insert("全部基金数".to_string(), Value::String(cells[4].clone()));
            data.insert("全部经理数".to_string(), Value::String(cells[5].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 东方财富 - 基金市场管理规模走势图
pub async fn fund_aum_trend_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Company/home/GetFundTotalScaleForChart";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求规模走势图失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口状态码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    if let (Some(x_arr), Some(y_arr)) = (json_val["x"].as_array(), json_val["y"].as_array()) {
        for (x, y) in x_arr.iter().zip(y_arr.iter()) {
            let mut data = HashMap::new();
            data.insert("date".to_string(), x.clone());
            data.insert("value".to_string(), y.clone());
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 实时盘中估值
pub async fn fund_value_estimation_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://api.fund.eastmoney.com/FundGZ/GetFundGZList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("type", "0"),
            ("sort", "3"),
            ("orderType", "desc"),
            ("pageIndex", "1"),
            ("pageSize", "2000"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求估值网关失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("估值接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["Data"]["list"]
        .as_array()
        .ok_or("缺失 Data.list 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "FCODE" => "基金代码",
                    "SHORTNAME" => "基金简称",
                    "GSZ" => "实时估算净值",
                    "GSZZL" => "估算涨跌幅",
                    "GZTIME" => "估算时间",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 天天基金 - 基金规模变动大表
pub async fn fund_scale_change_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/FundDataPortfolio_Interface.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("dt", "9"),
            ("pi", "1"),
            ("pn", "500"),
            ("mc", "hypzDetail"),
            ("st", "desc"),
            ("sc", "reportdate"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求规模变动失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到规模变动边界")?;
    let end = text.rfind('}').ok_or("找不到规模变动结尾")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("解析失败: {}", e))?;

    let arr = json_val["data"].as_array().ok_or("缺失 data 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("截止日期".to_string(), r[0].clone());
                data.insert("基金家数".to_string(), r[1].clone());
                data.insert("期间申购".to_string(), r[2].clone());
                data.insert("期间赎回".to_string(), r[3].clone());
                data.insert("期末总份额".to_string(), r[4].clone());
                data.insert("期末净资产".to_string(), r[5].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 天天基金 - 基金费率与运作费用规则
pub async fn fund_fee_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://fundf10.eastmoney.com/jjfl_{}.html", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求基金费率明细失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table.box tr").unwrap();
    let cell_selector = scraper::Selector::parse("td, th").unwrap();

    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if cells.len() >= 2 {
            let mut data = HashMap::new();
            data.insert("费用类型/说明".to_string(), Value::String(cells[0].clone()));
            data.insert("费率或条件".to_string(), Value::String(cells[1].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 开放式基金每日净值全量
pub async fn fund_open_fund_daily_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Data/Fund_JJJZ_Data.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("t", "1"),
            ("page", "1,50000"),
            ("js", "reData"),
            ("sort", "fcode,asc"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求开放式基金每日净值失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let json_text = text.strip_prefix("var reData=").ok_or("提取 JS 数据失败")?;

    let json_val: Value =
        serde_json::from_str(json_text).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let arr = json_val["datas"].as_array().ok_or("未获得 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 5 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[0].clone());
                data.insert("基金简称".to_string(), r[1].clone());
                data.insert("单位净值".to_string(), r[3].clone());
                data.insert("累计净值".to_string(), r[4].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 天天基金 - 货币型基金每日收益
pub async fn fund_money_fund_daily_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/HBJJ_data.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[("v", "0.12345678"), ("page", "1,5000")])
        .send()
        .await
        .map_err(|e| format!("请求货币型基金收益失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到包含 JSON 的边界")?;
    let end = text.rfind('}').ok_or("找不到 JSON 结束位置")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let arr = json_val["datas"].as_array().ok_or("未获得 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[0].clone());
                data.insert("基金简称".to_string(), r[1].clone());
                data.insert("万份收益".to_string(), r[2].clone());
                data.insert("7日年化收益率".to_string(), r[3].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 东方财富 - 基金公司历年管理规模排行
pub async fn fund_aum_hist_em(year: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!(
        "https://fund.eastmoney.com/Company/home/HistoryScaleTable?year={}",
        year
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求历年规模失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table tr").unwrap();
    let cell_selector = scraper::Selector::parse("td, th").unwrap();

    let mut is_header = true;
    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if is_header || cells.is_empty() {
            is_header = false;
            continue;
        }

        if cells.len() >= 3 {
            let mut data = HashMap::new();
            data.insert("序号".to_string(), Value::String(cells[0].clone()));
            data.insert("基金公司".to_string(), Value::String(cells[1].clone()));
            data.insert("总规模".to_string(), Value::String(cells[2].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 新浪财经 - ETF 基金分类与行情
pub async fn fund_etf_category_sina(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let node = match symbol {
        "股票型" => "etf_hq_fund",
        "QDII" => "qdii_etf_hq_fund",
        _ => "etf_hq_fund",
    };

    let url = "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("page", "1"),
            ("num", "500"),
            ("sort", "symbol"),
            ("asc", "1"),
            ("node", node),
        ])
        .send()
        .await
        .map_err(|e| format!("请求新浪 ETF 行情失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("新浪接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val.as_array().ok_or("缺失 json 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "symbol" => "代码",
                    "name" => "名称",
                    "trade" => "最新价",
                    "changepercent" => "涨跌幅",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 上海证券交易所 - ETF 规模分布
pub async fn fund_etf_scale_sse() -> Result<Vec<MacroItem>, String> {
    let url = "https://query.sse.com.cn/common41/getBaseEtfInfo.do?sqlId=COMMON_SSE_ZQPX_ETF_ZJS_L";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://www.sse.com.cn/")
        .send()
        .await
        .map_err(|e| format!("请求上交所 ETF 规模失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("上交所接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["result"].as_array().ok_or("缺失 result 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 深交所 - ETF 规模与日报分布
pub async fn fund_etf_scale_szse() -> Result<Vec<MacroItem>, String> {
    let url =
        "https://www.szse.cn/api/report/ShowReport/data?SHOWBD_PROCODE=SHOWBD_1002&CATALOGID=1945";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求深交所 ETF 规模失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("深交所接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val[0]["data"]
        .as_array()
        .ok_or("缺失深交所 data 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 新浪财经 - 开放式基金规模
pub async fn fund_scale_open_sina() -> Result<Vec<MacroItem>, String> {
    let url = "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("page", "1"),
            ("num", "500"),
            ("sort", "symbol"),
            ("asc", "1"),
            ("node", "open_fund"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求新浪开放式基金规模失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("新浪接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val.as_array().ok_or("缺失 json 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "symbol" => "基金代码",
                    "name" => "基金简称",
                    "trade" => "单位净值",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 同花顺理财 - 基金数据-每日净值与分类实时行情
pub async fn fund_etf_category_ths(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let inner_symbol = match symbol {
        "股票型" => "gpx",
        "债券型" => "zqx",
        "混合型" => "hhx",
        "LOF" => "LOF",
        "QDII" => "QDII",
        "保本型" => "bbx",
        "指数型" => "zsx",
        "全部" => "all",
        _ => "ETF",
    };

    let url = format!(
        "https://fund.10jqka.com.cn/data/Net/info/{}_rate_desc_0_0_1_9999_0_0_0_jsonp_g.html",
        inner_symbol
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺分类净值失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到包含 JSON 的边界")?;
    let end = text.rfind('}').ok_or("找不到 JSON 结束位置")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let data_map = json_val["data"]["data"]
        .as_object()
        .ok_or("缺失 data.data 对象")?;

    let mut result = Vec::new();
    for (_k, v) in data_map {
        let mut data = HashMap::new();
        if let Some(obj) = v.as_object() {
            for (col_k, col_v) in obj {
                let name = match col_k.as_str() {
                    "code" => "基金代码",
                    "name" => "基金名称",
                    "typename" => "基金类型",
                    "net" => "单位净值",
                    "totalnet" => "累计净值",
                    "rate" => "增长率",
                    _ => col_k,
                };
                data.insert(name.to_string(), col_v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 东方财富 - ETF 历史日线/分钟行情
pub async fn fund_etf_hist_em(symbol: &str, period: &str) -> Result<Vec<MacroItem>, String> {
    let klt = match period {
        "1" => "1",
        "5" => "5",
        "15" => "15",
        "30" => "30",
        "60" => "60",
        _ => "101", // 默认日线
    };

    // 简单判断市场前缀（上交所 1.，深交所 0.）
    let secid = if symbol.starts_with("51") || symbol.starts_with("56") || symbol.starts_with("58")
    {
        format!("1.{}", symbol)
    } else {
        format!("0.{}", symbol)
    };

    let url = "https://push2his.eastmoney.com/api/qt/stock/kline/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("secid", secid.as_str()),
            ("klt", klt),
            ("fqt", "1"),
            ("lmt", "50000"),
            ("end", "20500000"),
            ("iscca", "1"),
            ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8"),
            (
                "fields2",
                "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61,f62,f63,f64",
            ),
            ("ut", "f057cbcbce2a86e2866ab8877db1d059"),
            ("forcect", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 ETF K线失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ETF K线接口错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"]["klines"]
        .as_array()
        .ok_or("未获得 klines 数据")?;

    let mut result = Vec::new();
    for row in arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split(',').collect();
            if parts.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("日期/时间".to_string(), Value::String(parts[0].to_string()));
                data.insert("开盘".to_string(), Value::String(parts[1].to_string()));
                data.insert("收盘".to_string(), Value::String(parts[2].to_string()));
                data.insert("最高".to_string(), Value::String(parts[3].to_string()));
                data.insert("最低".to_string(), Value::String(parts[4].to_string()));
                data.insert("成交量".to_string(), Value::String(parts[5].to_string()));
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 东方财富 - LOF 历史日线行情
pub async fn fund_lof_hist_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    fund_etf_hist_em(symbol, "daily").await
}
