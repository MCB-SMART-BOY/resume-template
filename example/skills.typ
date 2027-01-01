#import "/resume.typ": section, skills

#section("技术能力", "SKILLS")[
  #skills(
    ([核心语言], [用 Rust、Go 编写网络服务与命令行工具，用 TypeScript 开发交互界面，用 Python 处理观测数据。]),
    ([后端开发], [基于 Tokio、Axum 与 PostgreSQL 构建 REST API，通过幂等键和事务处理并发写入与重复请求。]),
    ([数据存储], [熟悉 B+ 树、预写日志、时间分区和列式压缩，能结合查询计划分析索引命中率和磁盘读写开销。]),
    ([前端开发], [用 Vue、D3.js 和 Canvas 绘制交互式图表，通过 WebSocket 推送实时事件，支持断线续传与历史回放。]),
    // region full
    ([消息队列], [熟悉分区路由、消费位点管理与故障恢复，为断网和慢消费者设计本地缓冲与流量控制机制。]),
    ([系统环境], [使用 Linux、Docker 与 Git 管理开发环境，结合 Prometheus 和 Grafana 排查请求延迟与队列积压。]),
    ([构建发布], [通过 GitHub Actions 构建 Linux、macOS 和 Windows 安装包，管理发行版本、更新日志与升级脚本。]),
    // endregion full
  )
]
