#import "../resume.typ": resume, section, entry, contact, tags, project

#show: resume.with(
  name: "八爪猫",
  role: "开源平台工程师 / 深海全栈开发 / 八触手协作",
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

#context {
  assert(counter(page).final().first() >= 2)
  assert.eq(query(heading.where(level: 3)).len(), 12)
  assert.eq(query(link).len(), 2)
}
