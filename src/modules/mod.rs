//! 按业务域组织的 API、服务与 DTO 模块

pub mod ak;
pub mod health;

#[cfg(feature = "swagger")]
pub mod api_docs;

use actix_web::web;

/// 配置所有 API 路由
///
/// 所有接口统一使用 /api/v1 前缀
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            .configure(health::api::config)
            .configure(ak::api::config),
    );
}
