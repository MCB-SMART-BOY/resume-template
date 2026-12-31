#import "../resume.typ": resume, section, entry, contact, tags, project, skills, awards, brief, tech, result

#show: resume.with(
  name: "八爪猫",
  role: "开源平台工程师 / 深海全栈开发 / 八触手协作",
  summary: ([#tech[OctoStudio] 平台维护者], [发布 #result[8 个版本]]),
  contacts: (
    contact("phone", "(+00) 888-8888"),
    contact("email", "octocat.long.address@example.org"),
    contact("github", "octocat-developer", url: "https://example.org"),
    contact("location", "上海"),
  ),
)

#section("开源项目", "OPEN SOURCE")
#project("OctoStudio", "https://example.org/studio")[开源协作平台。]
#tags(label: none, "Octo.js", "Octolang", "GitHub API", "D3.js", "WebSocket", "OctoScript",
  "Sonar Charts", "TentacleDB", "GitHub Actions", "持续交付", "可观测性")

#for i in range(12) [
  #entry("项目 " + str(i), "2012.07 - 至今", tech: ("Octolang", "ReefDB", "Git"))

  + *事件总线*：#("设计八通道消息路由，让 8 条触手可独立处理任务。" * 3)
  + *快速交付*：缩短部署所需时间。
]

#section("技术能力", none)
#skills(([开发], [#tech[Octolang]、OctoScript]), ([协作], [Git]))
#brief[跨项目维护基础工具。]
#awards(single-column: true, [2014 年 #result[最佳协作奖]], [2015 年 #result[开源贡献奖]])

#context {
  assert(counter(page).final().first() >= 2)
  assert.eq(query(heading.where(level: 3)).len(), 12)
  assert.eq(query(link).len(), 2)
  // 三项成果与每个项目的两处重点都用原版靛蓝粗体。
  assert.eq(query(strong).len(), 12 * 2 + 3)
  assert.eq(query(highlight).len(), 0)
}
