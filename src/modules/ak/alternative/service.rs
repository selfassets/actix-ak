//! 河北省空气质量预报数据服务。

use super::dto::HebeiAirQualityItem;
use chrono::{Duration, Local};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde_json::Value;

const HEBEI_AIR_QUALITY_URL: &str = "http://218.11.10.130:8080/api/hour/130000.xml";

pub async fn alternative_migration_area_baidu(
    area: &str,
    indicator: &str,
    date: &str,
) -> Result<Vec<crate::modules::ak::macro_data::dto::MacroItem>, String> {
    let dates = if date.is_empty() {
        let today = Local::now().date_naive();
        (1..=7)
            .map(|offset| {
                (today - Duration::days(offset))
                    .format("%Y%m%d")
                    .to_string()
            })
            .collect()
    } else {
        vec![date.to_string()]
    };

    for date in dates {
        let mut rows = crate::modules::ak::migration::service::get_migration_area_baidu(
            area, indicator, &date,
        )
        .await?;
        if rows.is_empty() {
            continue;
        }
        for row in &mut rows {
            if let Some(value) = row.data.remove("城市名称") {
                row.data.insert("city_name".to_string(), value);
            }
            if let Some(value) = row.data.remove("省份名称") {
                row.data.insert("province_name".to_string(), value);
            }
            if let Some(value) = row.data.remove("比例") {
                row.data
                    .insert("value".to_string(), parse_json_number(value));
            }
        }
        return Ok(rows);
    }

    Err(format!(
        "百度迁徙没有 {} 在 {} 的数据；当天和前一两天的数据尚未发布，过早的日期也已不提供",
        area,
        if date.is_empty() {
            "最近 7 天"
        } else {
            date
        }
    ))
}

pub async fn alternative_migration_scale_baidu(
    area: &str,
    indicator: &str,
) -> Result<Vec<crate::modules::ak::macro_data::dto::MacroItem>, String> {
    let mut rows =
        crate::modules::ak::migration::service::get_migration_scale_baidu(area, indicator).await?;
    for row in &mut rows {
        if let Some(value) = row.data.get_mut("迁徙规模指数") {
            *value = parse_json_number(value.clone());
        }
    }
    Ok(rows)
}

pub async fn alternative_air_quality_hebei() -> Result<Vec<HebeiAirQualityItem>, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|err| format!("构建 HTTP 客户端失败: {}", err))?
        .get(HEBEI_AIR_QUALITY_URL)
        .send()
        .await
        .map_err(|err| format!("请求河北省空气质量数据失败: {}", err))?;

    if !response.status().is_success() {
        return Err(format!(
            "河北省空气质量接口返回状态码错误: {}",
            response.status()
        ));
    }

    let xml = response
        .text()
        .await
        .map_err(|err| format!("读取河北省空气质量响应失败: {}", err))?;
    parse_hebei_air_quality(&xml)
}

fn parse_hebei_air_quality(xml: &str) -> Result<Vec<HebeiAirQualityItem>, String> {
    let mut reader = Reader::from_str(xml);
    reader.trim_text(true);

    let mut result = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut city_name: Option<String> = None;
    let mut pointer: Option<HebeiAirQualityItem> = None;
    let mut poll_name: Option<String> = None;
    let mut buffer = Vec::new();

    loop {
        match reader
            .read_event_into(&mut buffer)
            .map_err(|err| format!("解析河北省空气质量 XML 失败: {}", err))?
        {
            Event::Start(element) => {
                let name = String::from_utf8_lossy(element.name().as_ref()).into_owned();
                match name.as_str() {
                    "Pointer" => {
                        pointer = Some(HebeiAirQualityItem {
                            city: city_name.clone(),
                            ..Default::default()
                        });
                    }
                    "Poll" => poll_name = None,
                    _ => {}
                }
                stack.push(name);
            }
            Event::Text(text) => {
                let value = text
                    .unescape()
                    .map_err(|err| format!("解码河北省空气质量 XML 文本失败: {}", err))?
                    .into_owned();
                if let Some(tag) = stack.last().map(String::as_str) {
                    let parent = stack.get(stack.len().saturating_sub(2)).map(String::as_str);
                    match (parent, tag) {
                        (Some("City"), "Name") if pointer.is_none() => {
                            city_name = Some(value);
                        }
                        (Some("Poll"), "Name") => poll_name = Some(value),
                        (Some("Poll"), "Value" | "IAQI") => {
                            if let (Some(item), Some(poll)) =
                                (pointer.as_mut(), poll_name.as_deref())
                            {
                                set_poll_value(item, poll, tag, &value);
                            }
                        }
                        (Some("Pointer"), _) => {
                            if let Some(item) = pointer.as_mut() {
                                set_pointer_value(item, tag, &value);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::End(element) => {
                let name = String::from_utf8_lossy(element.name().as_ref()).into_owned();
                match name.as_str() {
                    "Pointer" => {
                        if let Some(item) = pointer.take() {
                            result.push(item);
                        }
                    }
                    "Poll" => poll_name = None,
                    "City" => city_name = None,
                    _ => {}
                }
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }

    Ok(result)
}

fn set_pointer_value(item: &mut HebeiAirQualityItem, tag: &str, value: &str) {
    match tag {
        "Name" => item.station = Some(value.to_string()),
        "Region" => item.region = Some(value.to_string()),
        "DataTime" => item.datetime = Some(value.to_string()),
        "AQI" => item.aqi = parse_number(value),
        "Level" => item.level = Some(value.to_string()),
        "MaxPoll" => item.max_poll = Some(value.to_string()),
        "CLng" => item.longitude = parse_number(value),
        "CLat" => item.latitude = parse_number(value),
        _ => {}
    }
}

fn set_poll_value(item: &mut HebeiAirQualityItem, poll: &str, tag: &str, value: &str) {
    let number = parse_number(value);
    let is_iaqi = tag == "IAQI";
    match (poll, is_iaqi) {
        ("SO2", false) => item.so2_value = number,
        ("SO2", true) => item.so2_iaqi = number,
        ("CO", false) => item.co_value = number,
        ("CO", true) => item.co_iaqi = number,
        ("NO2", false) => item.no2_value = number,
        ("NO2", true) => item.no2_iaqi = number,
        ("O3-1H", false) => item.o3_1h_value = number,
        ("O3-1H", true) => item.o3_1h_iaqi = number,
        ("O3-8H", false) => item.o3_8h_value = number,
        ("O3-8H", true) => item.o3_8h_iaqi = number,
        ("PM2.5", false) => item.pm25_value = number,
        ("PM2.5", true) => item.pm25_iaqi = number,
        ("PM10", false) => item.pm10_value = number,
        ("PM10", true) => item.pm10_iaqi = number,
        _ => {}
    }
}

fn parse_number(value: &str) -> Option<f64> {
    value.trim().parse().ok()
}

fn parse_json_number(value: Value) -> Value {
    match value {
        number @ Value::Number(_) => number,
        Value::String(value) => value
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_hebei_air_quality;

    #[test]
    fn parses_hebei_air_quality_records_and_numeric_pollutants() {
        let xml = r#"
            <Root>
                <City>
                    <Name>唐山市</Name>
                    <Pointer>
                        <Region>路北区</Region>
                        <Name>监测站一</Name>
                        <DataTime>2024-04-25 17:00:00</DataTime>
                        <AQI>42</AQI>
                        <Level>优</Level>
                        <MaxPoll>无</MaxPoll>
                        <CLng>118.18</CLng>
                        <CLat>39.63</CLat>
                        <Poll><Name>SO2</Name><Value>1</Value><IAQI>2</IAQI></Poll>
                        <Poll><Name>CO</Name><Value>3</Value><IAQI>4</IAQI></Poll>
                        <Poll><Name>NO2</Name><Value>5</Value><IAQI>6</IAQI></Poll>
                        <Poll><Name>O3-1H</Name><Value>7</Value><IAQI>8</IAQI></Poll>
                        <Poll><Name>O3-8H</Name><Value>9</Value><IAQI>10</IAQI></Poll>
                        <Poll><Name>PM2.5</Name><Value>11</Value><IAQI>12</IAQI></Poll>
                        <Poll><Name>PM10</Name><Value>13</Value><IAQI>14</IAQI></Poll>
                    </Pointer>
                    <Pointer><Name>监测站二</Name></Pointer>
                </City>
            </Root>
        "#;

        let rows = parse_hebei_air_quality(xml).expect("valid XML should parse");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].city.as_deref(), Some("唐山市"));
        assert_eq!(rows[0].region.as_deref(), Some("路北区"));
        assert_eq!(rows[0].aqi, Some(42.0));
        assert_eq!(rows[0].longitude, Some(118.18));
        assert_eq!(rows[0].so2_value, Some(1.0));
        assert_eq!(rows[0].so2_iaqi, Some(2.0));
        assert_eq!(rows[0].co_value, Some(3.0));
        assert_eq!(rows[0].co_iaqi, Some(4.0));
        assert_eq!(rows[0].no2_value, Some(5.0));
        assert_eq!(rows[0].no2_iaqi, Some(6.0));
        assert_eq!(rows[0].o3_1h_value, Some(7.0));
        assert_eq!(rows[0].o3_1h_iaqi, Some(8.0));
        assert_eq!(rows[0].o3_8h_value, Some(9.0));
        assert_eq!(rows[0].o3_8h_iaqi, Some(10.0));
        assert_eq!(rows[0].pm25_value, Some(11.0));
        assert_eq!(rows[0].pm25_iaqi, Some(12.0));
        assert_eq!(rows[0].pm10_value, Some(13.0));
        assert_eq!(rows[0].pm10_iaqi, Some(14.0));
        assert_eq!(rows[1].station.as_deref(), Some("监测站二"));
        assert_eq!(rows[1].pm25_value, None);

        let serialized = serde_json::to_value(&rows[0]).expect("record should serialize");
        assert_eq!(serialized["城市"], "唐山市");
        assert_eq!(serialized["臭氧1小时_浓度"], 7.0);
        assert_eq!(serialized["PM10_IAQI"], 14.0);
        assert!(serde_json::to_value(&rows[1]).unwrap()["PM2.5_浓度"].is_null());
    }

    #[test]
    fn rejects_malformed_xml() {
        assert!(parse_hebei_air_quality("<Root><City></Root>").is_err());
    }
}
