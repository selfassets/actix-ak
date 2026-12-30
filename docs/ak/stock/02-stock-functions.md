# AkShare 股票函数清单

本页列出 `akshare/__init__.py` 中公开导出的 393 个 `stock_*` 函数。统一请求入口为 `GET /api/v1/ak/stock/{function}`；将函数参数按查询参数传入。参数标记为“必填/可选”依据对应 Python 函数签名，函数实现会应用默认值。

响应采用 `{ "success": true, "data": ..., "error": null }` 结构。表格数据以 JSON 行数组返回。

| 子目录 | 接口数量 |
| :--- | ---: |
| `board` | 49 |
| `finance` | 46 |
| `flow` | 63 |
| `holder` | 31 |
| `issue` | 51 |
| `other` | 16 |
| `quote` | 79 |
| `research` | 38 |
| `valuation` | 20 |

## board (49)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_board_change_em` | 无（使用默认值） |
| `stock_board_concept_cons_em` | `symbol (可选)` |
| `stock_board_concept_hist_em` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_board_concept_hist_min_em` | `symbol (可选)`, `period (可选)` |
| `stock_board_concept_index_ths` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_board_concept_info_ths` | `symbol (可选)` |
| `stock_board_concept_name_em` | 无（使用默认值） |
| `stock_board_concept_name_ths` | 无（使用默认值） |
| `stock_board_concept_spot_em` | `symbol (可选)` |
| `stock_board_concept_summary_ths` | 无（使用默认值） |
| `stock_board_industry_cons_em` | `symbol (可选)` |
| `stock_board_industry_hist_em` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_board_industry_hist_min_em` | `symbol (可选)`, `period (可选)` |
| `stock_board_industry_index_ths` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_board_industry_info_ths` | `symbol (可选)` |
| `stock_board_industry_name_em` | 无（使用默认值） |
| `stock_board_industry_name_ths` | 无（使用默认值） |
| `stock_board_industry_spot_em` | `symbol (可选)` |
| `stock_board_industry_summary_ths` | 无（使用默认值） |
| `stock_changes_em` | `symbol (可选)` |
| `stock_classify_sina` | `symbol (可选)` |
| `stock_comment_detail_scrd_desire_em` | `symbol (可选)` |
| `stock_comment_detail_scrd_focus_em` | `symbol (可选)` |
| `stock_comment_detail_zhpj_lspf_em` | `symbol (可选)` |
| `stock_comment_detail_zlkp_jgcyd_em` | `symbol (可选)` |
| `stock_comment_em` | 无（使用默认值） |
| `stock_hk_hot_rank_detail_em` | `symbol (可选)` |
| `stock_hk_hot_rank_detail_realtime_em` | `symbol (可选)` |
| `stock_hk_hot_rank_em` | 无（使用默认值） |
| `stock_hk_hot_rank_latest_em` | `symbol (可选)` |
| `stock_hot_deal_xq` | `symbol (可选)` |
| `stock_hot_follow_xq` | `symbol (可选)` |
| `stock_hot_keyword_em` | `symbol (可选)` |
| `stock_hot_rank_detail_em` | `symbol (可选)` |
| `stock_hot_rank_detail_realtime_em` | `symbol (可选)` |
| `stock_hot_rank_em` | 无（使用默认值） |
| `stock_hot_rank_latest_em` | `symbol (可选)` |
| `stock_hot_rank_relate_em` | `symbol (可选)` |
| `stock_hot_search_baidu` | `symbol (可选)`, `date (可选)`, `time (可选)` |
| `stock_hot_tweet_xq` | `symbol (可选)` |
| `stock_hot_up_em` | 无（使用默认值） |
| `stock_inner_trade_xq` | 无（使用默认值） |
| `stock_ipo_benefit_ths` | 无（使用默认值） |
| `stock_irm_ans_cninfo` | `symbol (可选)` |
| `stock_irm_cninfo` | `symbol (可选)` |
| `stock_sector_detail` | `sector (可选)` |
| `stock_sector_spot` | `indicator (可选)` |
| `stock_sns_sseinfo` | `symbol (可选)` |
| `stock_xgsr_ths` | 无（使用默认值） |

## finance (46)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_allotment_cninfo` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_balance_sheet_by_report_delisted_em` | `symbol (可选)` |
| `stock_balance_sheet_by_report_em` | `symbol (可选)` |
| `stock_balance_sheet_by_yearly_em` | `symbol (可选)` |
| `stock_balance_sheet_ths` | `symbol (可选)`, `indicator (可选)` |
| `stock_cash_flow_sheet_by_quarterly_em` | `symbol (可选)` |
| `stock_cash_flow_sheet_by_report_delisted_em` | `symbol (可选)` |
| `stock_cash_flow_sheet_by_report_em` | `symbol (可选)` |
| `stock_cash_flow_sheet_by_yearly_em` | `symbol (可选)` |
| `stock_cash_flow_sheet_ths` | `symbol (可选)`, `indicator (可选)` |
| `stock_financial_hk_analysis_indicator_em` | `symbol (可选)`, `indicator (可选)` |
| `stock_financial_hk_report_em` | `symbol (可选)`, `indicator (可选)`, `period (可选)` |
| `stock_financial_key_indicator_ths` | `symbol (可选)`, `indicator (可选)` |
| `stock_financial_us_analysis_indicator_em` | `symbol (可选)`, `indicator (可选)` |
| `stock_financial_us_report_em` | `symbol (可选)`, `indicator (可选)`, `period (可选)` |
| `stock_industry_category_cninfo` | `symbol (可选)` |
| `stock_industry_change_cninfo` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_ipo_summary_cninfo` | `symbol (可选)` |
| `stock_lrb_em` | `date (可选)` |
| `stock_management_change_ths` | `symbol (可选)` |
| `stock_profile_cninfo` | `symbol (可选)` |
| `stock_profit_sheet_by_quarterly_em` | `symbol (可选)` |
| `stock_profit_sheet_by_report_delisted_em` | `symbol (可选)` |
| `stock_profit_sheet_by_report_em` | `symbol (可选)` |
| `stock_profit_sheet_by_yearly_em` | `symbol (可选)` |
| `stock_profit_sheet_ths` | `symbol (可选)`, `indicator (可选)` |
| `stock_report_disclosure` | `market (可选)`, `period (可选)` |
| `stock_share_change_cninfo` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_shareholder_change_ths` | `symbol (可选)` |
| `stock_sy_em` | `date (可选)` |
| `stock_sy_hy_em` | `date (可选)` |
| `stock_sy_jz_em` | `date (可选)` |
| `stock_sy_profile_em` | 无（使用默认值） |
| `stock_sy_yq_em` | `date (可选)` |
| `stock_xjll_em` | `date (可选)` |
| `stock_yjbb_em` | `date (可选)` |
| `stock_yjkb_em` | `date (可选)` |
| `stock_yjyg_em` | `date (可选)` |
| `stock_yysj_em` | `symbol (可选)`, `date (可选)` |
| `stock_zcfz_bj_em` | `date (可选)` |
| `stock_zcfz_em` | `date (可选)` |
| `stock_zh_a_disclosure_relation_cninfo` | `symbol (可选)`, `market (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_zh_a_disclosure_report_cninfo` | `symbol (可选)`, `market (可选)`, `keyword (可选)`, `category (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_zh_a_gbjg_em` | `symbol (可选)` |
| `stock_zygc_em` | `symbol (可选)` |
| `stock_zyjs_ths` | `symbol (可选)` |

## flow (63)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_account_statistics_em` | 无（使用默认值） |
| `stock_cyq_em` | `symbol (可选)`, `adjust (可选)` |
| `stock_dzjy_detail_em` | `symbol (可选)` |
| `stock_dzjy_hygtj` | `symbol (可选)` |
| `stock_dzjy_hyyybtj` | `symbol (可选)` |
| `stock_dzjy_mrmx` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_dzjy_mrtj` | `start_date (可选)`, `end_date (可选)` |
| `stock_dzjy_sctj` | 无（使用默认值） |
| `stock_dzjy_yybph` | `symbol (可选)` |
| `stock_fund_flow_big_deal_ths` | 无（使用默认值） |
| `stock_fund_flow_concept_hist_em` | `symbol (可选)` |
| `stock_fund_flow_concept_ths` | `symbol (可选)` |
| `stock_fund_flow_individual_hist_em` | `symbol (可选)`, `market (可选)` |
| `stock_fund_flow_individual_rank_em` | `indicator (可选)` |
| `stock_fund_flow_individual_ths` | `symbol (可选)` |
| `stock_fund_flow_industry_ths` | `symbol (可选)` |
| `stock_fund_flow_main_em` | `symbol (可选)` |
| `stock_fund_flow_market_em` | 无（使用默认值） |
| `stock_fund_flow_sector_hist_em` | `symbol (可选)` |
| `stock_fund_flow_sector_rank_em` | `indicator (可选)`, `sector_type (可选)` |
| `stock_fund_flow_sector_summary_em` | `symbol (可选)`, `indicator (可选)` |
| `stock_hk_ggt_components_em` | 无（使用默认值） |
| `stock_hsgt_fund_flow_summary_em` | 无（使用默认值） |
| `stock_hsgt_fund_min_em` | `symbol (可选)` |
| `stock_hsgt_hist_em` | `symbol (可选)` |
| `stock_hsgt_individual_detail_em` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_hsgt_individual_em` | `symbol (可选)` |
| `stock_hsgt_institution_statistics_em` | `market (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_hsgt_stock_statistics_em` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_lh_yyb_capital` | 无（使用默认值） |
| `stock_lh_yyb_control` | 无（使用默认值） |
| `stock_lh_yyb_most` | 无（使用默认值） |
| `stock_lhb_detail_daily_sina` | `date (可选)` |
| `stock_lhb_detail_em` | `start_date (可选)`, `end_date (可选)` |
| `stock_lhb_ggtj_sina` | `symbol (可选)` |
| `stock_lhb_hyyyb_em` | `start_date (可选)`, `end_date (可选)` |
| `stock_lhb_jgmmtj_em` | `start_date (可选)`, `end_date (可选)` |
| `stock_lhb_jgmx_sina` | 无（使用默认值） |
| `stock_lhb_jgstatistic_em` | `symbol (可选)` |
| `stock_lhb_jgzz_sina` | `symbol (可选)` |
| `stock_lhb_stock_detail_date_em` | `symbol (可选)` |
| `stock_lhb_stock_detail_em` | `symbol (可选)`, `date (可选)`, `flag (可选)` |
| `stock_lhb_stock_statistic_em` | `symbol (可选)` |
| `stock_lhb_traderstatistic_em` | `symbol (可选)` |
| `stock_lhb_yyb_detail_em` | `symbol (可选)` |
| `stock_lhb_yybph_em` | `symbol (可选)` |
| `stock_lhb_yytj_sina` | `symbol (可选)` |
| `stock_margin_account_info` | 无（使用默认值） |
| `stock_margin_bse` | `date (可选)` |
| `stock_margin_detail_bse` | `date (可选)` |
| `stock_margin_detail_sse` | `date (可选)` |
| `stock_margin_detail_szse` | `date (可选)` |
| `stock_margin_ratio_pa` | `symbol (可选)`, `date (可选)` |
| `stock_margin_sse` | `start_date (可选)`, `end_date (可选)` |
| `stock_margin_sse_js` | 无（使用默认值） |
| `stock_margin_szse` | `date (可选)` |
| `stock_margin_szse_js` | 无（使用默认值） |
| `stock_margin_underlying_info_bse` | `date (可选)` |
| `stock_margin_underlying_info_szse` | `date (可选)` |
| `stock_sgt_reference_exchange_rate_sse` | 无（使用默认值） |
| `stock_sgt_reference_exchange_rate_szse` | 无（使用默认值） |
| `stock_sgt_settlement_exchange_rate_sse` | 无（使用默认值） |
| `stock_sgt_settlement_exchange_rate_szse` | 无（使用默认值） |

## holder (31)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_gddh_em` | 无（使用默认值） |
| `stock_gdfx_free_holding_analyse_em` | `date (可选)` |
| `stock_gdfx_free_holding_change_em` | `date (可选)` |
| `stock_gdfx_free_holding_detail_em` | `date (可选)` |
| `stock_gdfx_free_holding_statistics_em` | `date (可选)` |
| `stock_gdfx_free_holding_teamwork_em` | `symbol (可选)` |
| `stock_gdfx_free_top_10_em` | `symbol (可选)`, `date (可选)` |
| `stock_gdfx_holding_analyse_em` | `date (可选)` |
| `stock_gdfx_holding_change_em` | `date (可选)` |
| `stock_gdfx_holding_detail_em` | `date (可选)`, `indicator (可选)`, `symbol (可选)` |
| `stock_gdfx_holding_statistics_em` | `date (可选)` |
| `stock_gdfx_holding_teamwork_em` | `symbol (可选)` |
| `stock_gdfx_top_10_em` | `symbol (可选)`, `date (可选)` |
| `stock_ggcg_em` | `symbol (可选)` |
| `stock_gpzy_distribute_statistics_bank_em` | 无（使用默认值） |
| `stock_gpzy_distribute_statistics_company_em` | 无（使用默认值） |
| `stock_gpzy_individual_pledge_ratio_detail_em` | `symbol (必填)` |
| `stock_gpzy_industry_data_em` | 无（使用默认值） |
| `stock_gpzy_pledge_ratio_chinaclear` | `date (可选)` |
| `stock_gpzy_pledge_ratio_detail_em` | 无（使用默认值） |
| `stock_gpzy_pledge_ratio_em` | `date (可选)` |
| `stock_gpzy_profile_em` | 无（使用默认值） |
| `stock_institute_hold` | `symbol (可选)` |
| `stock_institute_hold_detail` | `symbol (可选)`, `quarter (可选)` |
| `stock_jgdy_detail_em` | `date (可选)` |
| `stock_jgdy_tj_em` | `date (可选)` |
| `stock_report_fund_hold` | `symbol (可选)`, `date (可选)` |
| `stock_report_fund_hold_detail` | `symbol (可选)`, `date (可选)` |
| `stock_yzxdr_em` | `date (可选)` |
| `stock_zh_a_gdhs` | `symbol (可选)` |
| `stock_zh_a_gdhs_detail_em` | `symbol (可选)` |

## issue (51)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_add_stock` | `symbol (可选)` |
| `stock_calendar_dividend_baidu` | `date (可选)`, `cookie (可选)` |
| `stock_calendar_report_baidu` | `date (可选)`, `cookie (可选)` |
| `stock_calendar_suspend_baidu` | `date (可选)`, `cookie (可选)` |
| `stock_circulate_stock_holder` | `symbol (可选)` |
| `stock_dividend_cninfo` | `symbol (可选)` |
| `stock_dxsyl_em` | 无（使用默认值） |
| `stock_fhps_detail_em` | `symbol (可选)` |
| `stock_fhps_detail_ths` | `symbol (可选)` |
| `stock_fhps_em` | `date (可选)` |
| `stock_financial_abstract` | `symbol (可选)` |
| `stock_financial_analysis_indicator` | `symbol (可选)`, `start_year (可选)` |
| `stock_financial_analysis_indicator_em` | `symbol (可选)`, `indicator (可选)` |
| `stock_financial_report_sina` | `symbol (可选)`, `indicator (可选)` |
| `stock_fund_stock_holder` | `symbol (可选)` |
| `stock_gsrl_gsdt_em` | `date (可选)` |
| `stock_history_dividend` | 无（使用默认值） |
| `stock_history_dividend_detail` | `symbol (可选)`, `indicator (可选)`, `date (可选)` |
| `stock_hk_fhpx_detail_ths` | `symbol (可选)` |
| `stock_info_a_code_name` | 无（使用默认值） |
| `stock_info_bj_name_code` | 无（使用默认值） |
| `stock_info_change_name` | `symbol (可选)` |
| `stock_info_sh_delist` | `symbol (可选)` |
| `stock_info_sh_name_code` | `symbol (可选)` |
| `stock_info_sz_change_name` | `symbol (可选)` |
| `stock_info_sz_delist` | `symbol (可选)` |
| `stock_info_sz_name_code` | `symbol (可选)` |
| `stock_ipo_declare_em` | 无（使用默认值） |
| `stock_ipo_hk_ths` | 无（使用默认值） |
| `stock_ipo_info` | `symbol (可选)` |
| `stock_ipo_review_em` | 无（使用默认值） |
| `stock_ipo_ths` | `symbol (可选)` |
| `stock_ipo_tutor_em` | 无（使用默认值） |
| `stock_main_stock_holder` | `symbol (可选)` |
| `stock_pg_em` | 无（使用默认值） |
| `stock_qbzf_em` | 无（使用默认值） |
| `stock_register_all_em` | 无（使用默认值） |
| `stock_register_bj` | 无（使用默认值） |
| `stock_register_cyb` | 无（使用默认值） |
| `stock_register_db` | 无（使用默认值） |
| `stock_register_kcb` | 无（使用默认值） |
| `stock_register_sh` | 无（使用默认值） |
| `stock_register_sz` | 无（使用默认值） |
| `stock_repurchase_em` | 无（使用默认值） |
| `stock_restricted_release_detail_em` | `start_date (可选)`, `end_date (可选)` |
| `stock_restricted_release_queue_em` | `symbol (可选)` |
| `stock_restricted_release_queue_sina` | `symbol (可选)` |
| `stock_restricted_release_stockholder_em` | `symbol (可选)`, `date (可选)` |
| `stock_restricted_release_summary_em` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_tfp_em` | `date (可选)` |
| `stock_xgsglb_em` | `symbol (可选)` |

## other (16)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_a_code_to_symbol` | `symbol (可选)` |
| `stock_esg_hz_sina` | 无（使用默认值） |
| `stock_esg_msci_sina` | 无（使用默认值） |
| `stock_esg_rft_sina` | 无（使用默认值） |
| `stock_esg_zd_sina` | 无（使用默认值） |
| `stock_rank_cxd_ths` | `symbol (可选)` |
| `stock_rank_cxfl_ths` | 无（使用默认值） |
| `stock_rank_cxg_ths` | `symbol (可选)` |
| `stock_rank_cxsl_ths` | 无（使用默认值） |
| `stock_rank_ljqd_ths` | 无（使用默认值） |
| `stock_rank_ljqs_ths` | 无（使用默认值） |
| `stock_rank_lxsz_ths` | 无（使用默认值） |
| `stock_rank_lxxd_ths` | 无（使用默认值） |
| `stock_rank_xstp_ths` | `symbol (可选)` |
| `stock_rank_xxtp_ths` | `symbol (可选)` |
| `stock_rank_xzjp_ths` | 无（使用默认值） |

## quote (79)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_area_summary_szse` | `date (可选)` |
| `stock_bid_ask_em` | `symbol (可选)` |
| `stock_bj_a_spot_em` | 无（使用默认值） |
| `stock_cy_a_spot_em` | 无（使用默认值） |
| `stock_deal_daily_sse` | `date (可选)` |
| `stock_hk_company_profile_em` | `symbol (可选)` |
| `stock_hk_dividend_payout_em` | `symbol (可选)` |
| `stock_hk_famous_spot_em` | 无（使用默认值） |
| `stock_hk_financial_indicator_em` | `symbol (可选)` |
| `stock_hk_growth_comparison_em` | `symbol (可选)` |
| `stock_hk_hist_em` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_hk_hist_min_em` | `symbol (可选)`, `period (可选)`, `adjust (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_hk_hist_sina` | `symbol (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_hk_main_board_spot_em` | 无（使用默认值） |
| `stock_hk_scale_comparison_em` | `symbol (可选)` |
| `stock_hk_security_profile_em` | `symbol (可选)` |
| `stock_hk_spot_em` | 无（使用默认值） |
| `stock_hk_spot_sina` | 无（使用默认值） |
| `stock_hk_valuation_comparison_em` | `symbol (可选)` |
| `stock_hsgt_sh_hk_spot_em` | 无（使用默认值） |
| `stock_individual_basic_info_hk_xq` | `symbol (可选)`, `token (可选)` |
| `stock_individual_basic_info_us_xq` | `symbol (可选)`, `token (可选)` |
| `stock_individual_basic_info_xq` | `symbol (可选)`, `token (可选)` |
| `stock_individual_info_em` | `symbol (可选)` |
| `stock_individual_spot_xq` | `symbol (可选)`, `token (可选)` |
| `stock_intraday_em` | `symbol (可选)` |
| `stock_intraday_sina` | `symbol (可选)`, `date (可选)` |
| `stock_kc_a_spot_em` | 无（使用默认值） |
| `stock_new_a_spot_em` | 无（使用默认值） |
| `stock_sector_summary_szse` | `symbol (可选)`, `date (可选)` |
| `stock_sh_a_spot_em` | 无（使用默认值） |
| `stock_summary_sse` | 无（使用默认值） |
| `stock_summary_szse` | `date (可选)` |
| `stock_sz_a_spot_em` | 无（使用默认值） |
| `stock_us_famous_spot_em` | `symbol (可选)` |
| `stock_us_hist_em` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_us_hist_min_em` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_us_hist_sina` | `symbol (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_us_name_sina` | 无（使用默认值） |
| `stock_us_pink_spot_em` | 无（使用默认值） |
| `stock_us_spot_em` | 无（使用默认值） |
| `stock_us_spot_sina` | 无（使用默认值） |
| `stock_zh_a_cdr_hist_sina` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_zh_a_hist_em` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_zh_a_hist_min_em` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_zh_a_hist_min_sina` | `symbol (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_zh_a_hist_pre_min_em` | `symbol (可选)`, `start_time (可选)`, `end_time (可选)` |
| `stock_zh_a_hist_sina` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_zh_a_hist_tx` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_zh_a_new` | 无（使用默认值） |
| `stock_zh_a_new_em` | 无（使用默认值） |
| `stock_zh_a_spot_em` | 无（使用默认值） |
| `stock_zh_a_spot_sina` | 无（使用默认值） |
| `stock_zh_a_spot_tx` | 无（使用默认值） |
| `stock_zh_a_st_em` | 无（使用默认值） |
| `stock_zh_a_stop_em` | 无（使用默认值） |
| `stock_zh_a_tick_tx` | `symbol (可选)` |
| `stock_zh_ab_comparison_em` | 无（使用默认值） |
| `stock_zh_ah_daily_tx` | `symbol (可选)`, `start_year (可选)`, `end_year (可选)`, `adjust (可选)` |
| `stock_zh_ah_name_tx` | 无（使用默认值） |
| `stock_zh_ah_spot_em` | 无（使用默认值） |
| `stock_zh_ah_spot_tx` | 无（使用默认值） |
| `stock_zh_b_hist_min_sina` | `symbol (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_zh_b_hist_sina` | `symbol (可选)`, `period (可选)`, `start_date (可选)`, `end_date (可选)`, `adjust (可选)` |
| `stock_zh_b_spot_em` | 无（使用默认值） |
| `stock_zh_b_spot_sina` | 无（使用默认值） |
| `stock_zh_dupont_comparison_em` | `symbol (可选)` |
| `stock_zh_growth_comparison_em` | `symbol (可选)` |
| `stock_zh_kcb_hist_sina` | `symbol (可选)`, `period (可选)`, `adjust (可选)` |
| `stock_zh_kcb_report_em` | `start_page (可选)`, `end_page (可选)` |
| `stock_zh_kcb_spot_sina` | 无（使用默认值） |
| `stock_zh_scale_comparison_em` | `symbol (可选)` |
| `stock_zh_valuation_comparison_em` | `symbol (可选)` |
| `stock_zt_pool_dtgc_em` | `date (可选)` |
| `stock_zt_pool_em` | `date (可选)` |
| `stock_zt_pool_previous_em` | `date (可选)` |
| `stock_zt_pool_strong_em` | `date (可选)` |
| `stock_zt_pool_sub_new_em` | `date (可选)` |
| `stock_zt_pool_zbgc_em` | `date (可选)` |

## research (38)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_analyst_detail_em` | `analyst_id (可选)`, `indicator (可选)` |
| `stock_analyst_rank_em` | `year (可选)` |
| `stock_cg_equity_mortgage_cninfo` | `date (可选)` |
| `stock_cg_guarantee_cninfo` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_cg_lawsuit_cninfo` | `symbol (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_hk_profit_forecast_et` | `symbol (可选)`, `indicator (可选)` |
| `stock_hold_control_cninfo` | `symbol (可选)` |
| `stock_hold_management_detail_cninfo` | `symbol (可选)` |
| `stock_hold_management_detail_em` | 无（使用默认值） |
| `stock_hold_management_person_em` | `symbol (可选)`, `name (可选)` |
| `stock_hold_num_cninfo` | `date (可选)` |
| `stock_individual_notice_report` | `symbol (可选)`, `indicator (可选)`, `start_date (可选)`, `end_date (可选)` |
| `stock_industry_clf_hist_sw` | 无（使用默认值） |
| `stock_industry_pe_ratio_cninfo` | `symbol (可选)`, `date (可选)` |
| `stock_institute_recommend` | `symbol (可选)` |
| `stock_institute_recommend_detail` | `symbol (可选)` |
| `stock_new_gh_cninfo` | 无（使用默认值） |
| `stock_new_ipo_cninfo` | 无（使用默认值） |
| `stock_news_cjzc_em` | 无（使用默认值） |
| `stock_news_em` | `symbol (可选)` |
| `stock_news_global_cls` | `symbol (可选)` |
| `stock_news_global_em` | 无（使用默认值） |
| `stock_news_global_futu` | 无（使用默认值） |
| `stock_news_global_sina` | 无（使用默认值） |
| `stock_news_global_ths` | 无（使用默认值） |
| `stock_news_main_cx` | 无（使用默认值） |
| `stock_notice_report` | `symbol (可选)`, `date (可选)` |
| `stock_profit_forecast_em` | `symbol (可选)` |
| `stock_profit_forecast_ths` | `symbol (可选)`, `indicator (可选)` |
| `stock_qsjy_em` | `date (可选)` |
| `stock_rating_forecast_cninfo` | `date (可选)` |
| `stock_research_report_em` | `symbol (可选)` |
| `stock_share_change_all_cninfo` | `symbol (可选)` |
| `stock_share_hold_change_bse` | `symbol (可选)` |
| `stock_share_hold_change_sse` | `symbol (可选)` |
| `stock_share_hold_change_szse` | `symbol (可选)` |
| `stock_target_price_js` | `symbol (可选)` |
| `stock_zdhtmx_em` | `start_date (可选)`, `end_date (可选)` |

## valuation (20)

| 函数名 | 参数 |
| :--- | :--- |
| `stock_a_all_pb` | 无（使用默认值） |
| `stock_a_below_net_asset_statistics` | `symbol (可选)` |
| `stock_a_congestion_lg` | 无（使用默认值） |
| `stock_a_gxl_lg` | `symbol (可选)` |
| `stock_a_high_low_statistics` | `symbol (可选)` |
| `stock_a_ttm_lyr` | 无（使用默认值） |
| `stock_buffett_index_lg` | 无（使用默认值） |
| `stock_ebs_lg` | 无（使用默认值） |
| `stock_hk_gxl_lg` | 无（使用默认值） |
| `stock_hk_indicator_eniu` | `symbol (可选)`, `indicator (可选)` |
| `stock_hk_valuation_baidu` | `symbol (可选)`, `indicator (可选)`, `period (可选)` |
| `stock_index_pb_lg` | `symbol (可选)` |
| `stock_index_pe_lg` | `symbol (可选)` |
| `stock_market_activity_legu` | 无（使用默认值） |
| `stock_market_pb_lg` | `symbol (可选)` |
| `stock_market_pe_lg` | `symbol (可选)` |
| `stock_us_valuation_baidu` | `symbol (可选)`, `indicator (可选)`, `period (可选)` |
| `stock_value_em` | `symbol (可选)` |
| `stock_zh_valuation_baidu` | `symbol (可选)`, `indicator (可选)`, `period (可选)` |
| `stock_zh_vote_baidu` | `symbol (可选)`, `indicator (可选)` |

[返回股票接口说明](01-stocks.md)
