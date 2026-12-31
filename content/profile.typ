#import "/resume.typ": contact, key

// 示例人物、项目和成果均为虚构。
#let profile = (
  name: "八爪猫",
  contacts: (
    contact("phone", "(+00) 888-8888"),
    contact("email", "octocat@example.com"),
    contact("github", "octocat", url: "https://example.com/octocat"),
  ),
  avatar: "/assets/avatar-example.svg",
  summary: (
    ([技术方向：], [Rust 与 Go 后端开发、分布式消息系统、时序数据存储、实时可视化与跨平台发布]),
    ([开源成果：], [开发并维护开源活动观测台 #key[OctoScope]、弱网消息队列 #key[InkMQ] 和时序数据库 #key[ReefDB]]),
  ),
)
