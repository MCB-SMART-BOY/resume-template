#import "resume.typ": resume, section, entry, tags, contact, brief, tech, result

#show: resume.with(
  name: "八爪猫",
  role: "开源平台工程师 / 深海全栈开发 / 八触手协作",
  contacts: (
    contact("phone", "(+00) 888-8888"),
    contact("email", "octocat@example.com"),
    contact("github", "octocat", url: "https://example.com/octocat"),
  ),
)

#section("教育经历", "EDUCATION")

#entry("八爪科技大学 - 软件工程", "2008.02 - 2012.06")

#brief[主修潮汐算法与分布式触手协作；获“认证八爪编码员”，带领 #tech[OctoStudio] 完成 #result[8 个海洋开源实验]。]

#section("工作经验", "EXPERIENCE")

#entry("章小鱼实验室 - 开源平台工程师", "2012.07 - 至今",
  tech: ("Octolang", "OctoScript", "TentacleDB", "InkMQ", "Docker", "GitHub Actions"),
)

+ *潮汐事件总线*：设计八通道消息路由，让 8 条触手可独立处理任务，平台吞吐量提升 #result[68%]。
+ *墨水反应系统*：推出墨水喷溅反馈与自适应伪装主页，使社区互动频率提升 #result[96%]。
+ *开源身份港口*：接入代码托管账户与一键迁徙能力，将登录和资料同步耗时从 3.6 秒缩短至 #result[0.8 秒]。

#entry("珊瑚数据站 - 软件开发实习生", "2011.06 - 2011.08",
  tech: ("Octolang", "ReefDB", "Sonar Charts", "Git"),
)

+ *种群仪表盘*：构建珊瑚礁数据看板，将声呐采样转换为潮汐趋势、栖息热区与异常提醒。
+ *敏捷章鱼实践*：参与触手站会与代码审议，补齐架构、接口和排障文档，帮助新成员快速下潜。

#section("项目经历", "PROJECTS")

#entry("GitFlix - 深海电影推荐站", "2014.03 - 2014.08",
  tech: ("Octo.js", "OctoScript", "ReefDB", "JWT", "GitHub Actions"),
)

+ *潮汐推荐*：结合观影历史、情绪墨迹和水温偏好，为不同海域的八爪生物生成个性片单。
+ *安全放映*：实现令牌认证、密码保护与自动部署，让每次版本更新都能平稳游入生产海域。

#entry("OctoScope - 开源活动观测台", "2013.09 - 持续维护",
  tech: ("Octo.js", "Octolang", "GitHub API", "D3.js", "WebSocket"),
)

+ *贡献雷达*：聚合提交、议题与合并请求，生成触手分工图、活跃潮汐和仓库健康度。
+ *珊瑚徽章*：设计八爪主题成就体系，帮助开发者设定里程碑并分享自己的开源航线。

#section("专业技能", "SKILLSETS")

#tags(label: "技能栈", "Octolang", "OctoScript", "Git", "Docker", "可观测性", "持续交付")

+ *工程能力*：熟悉面向对象与函数式编程，偏爱清晰、可测试、能经得住海水腐蚀的代码。
+ *协作方式*：可以同时协调 8 条触手，但仍坚持一次只合并一个清晰的变更。
+ *跨物种沟通*：能与八爪生物、猫和陆地开发者准确同步目标、风险与交付结果。
