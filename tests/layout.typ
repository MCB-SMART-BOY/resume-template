#let source = if "use-package" in sys.inputs {
  sys.inputs.at("resume-template")
} else {
  "../resume.typ"
}
#import source: (
  resume, section, entry, contact, tags, project, details, skills, awards, brief, tech, result,
)

#let last-contact = contact("location", "上海")

#show: resume.with(
  name: "八爪猫",
  role: "开源平台工程师 / 深海全栈开发 / 八触手协作",
  summary: (
    ([#metadata(0)<summary-label>技术方向：], [#metadata(0)<summary-text>#tech[OctoStudio] 平台维护者]),
    ([#metadata(0)<result-label>开源成果：], [#metadata(0)<result-text>发布 #result[8 个版本]]),
  ),
  contacts: (
    contact("phone", "(+00) 888-8888"),
    contact("email", "octocat.long.address@example.org"),
    contact("github", "octocat-developer", url: "https://example.org"),
    [#metadata(0)<contact-start>#last-contact],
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

// 用实际排版位置检查各栏的缩进，避免只验证能否编译。
#let track-punctuation(it) = [#metadata(it.text)<lead-punctuation>#it]
#section([#metadata(0)<section-start>项目经历], none)[
  #show regex("[「」：]"): track-punctuation
  #entry(
    title: [#metadata(0)<title-start>观测台],
    intro: [#metadata(0)<intro-start>汇总各站点的观测记录。],
  )[
    / #metadata(0)<point-start>历史查询: #metadata(0)<point-text>按#metadata(0)<first-line>站点查询历史记录。#linebreak()按#metadata(0)<continuation>日期筛选。
    / #metadata(0)<next-start>离线缓存: #metadata(0)<next-text>断网后从本地缓存中读取。

    - #metadata(0)<plain-start>本地保存原始数据。
    - #metadata(0)<plain-next>可导出采样记录。

    + #metadata(0)<step-start>先选择站点。
    + #metadata(0)<step-next>再导出记录。
  ]
]

#section("教育背景", none)[
  #details(([主修课程：], [#metadata(0)<course-start>数据库系统]))
]

#section("技术能力", none)[
  #show regex("[「」：]"): track-punctuation
  #skills(
    ([#metadata(0)<skill-label>核心语言], [#metadata(0)<skill-start>#tech[Octolang]、OctoScript]),
    ([后端开发], [WebSocket]),
    ([#metadata(0)<long-label>构建与发布], [#metadata(0)<long-start>Git]),
  )
]
#brief[跨项目维护基础工具。]
#awards(single-column: true, [2014 年 #result[最佳协作奖]], [2015 年 #result[开源贡献奖]])

#context {
  assert(counter(page).final().first() >= 2)
  let x(label) = query(label).first().location().position().x
  let y(label) = query(label).first().location().position().y
  // 这份长文档省略头像，摘要底纹一直延伸到右页边距。
  let end = x(<contact-start>) + measure(last-contact).width
  assert(calc.abs(end - (page.width - page.margin.length)) < 0.01pt)
  assert.eq(x(<summary-label>), x(<skill-label>))
  assert.eq(x(<result-label>), x(<skill-label>))
  assert.eq(x(<summary-text>), x(<skill-start>))
  assert.eq(x(<result-text>), x(<skill-start>))
  assert(x(<section-start>) < x(<title-start>))
  assert.eq(x(<title-start>), x(<intro-start>))
  assert(x(<point-start>) > x(<intro-start>))
  assert.eq(x(<point-start>), x(<next-start>))
  assert.eq(x(<point-start>), x(<skill-label>))
  assert.eq(x(<point-text>), x(<skill-start>))
  assert.eq(x(<point-text>), x(<next-text>))
  // 两行都在「按」字后取坐标，避免换行处的零宽标记停留在上一行。
  assert.eq(x(<first-line>), x(<continuation>))
  assert.eq(y(<point-start>), y(<first-line>))
  assert(y(<first-line>) < y(<continuation>))
  // 普通并列项和有先后次序的步骤仍保留各自的标记缩进。
  assert(x(<plain-start>) > x(<intro-start>))
  assert.eq(x(<plain-start>), x(<plain-next>))
  assert(x(<step-start>) > x(<intro-start>))
  assert.eq(x(<step-start>), x(<step-next>))
  assert.eq(x(<course-start>), x(<skill-start>))
  assert.eq(x(<long-label>), x(<skill-label>))
  assert.eq(x(<long-start>), x(<skill-start>))
  let marks = query(<lead-punctuation>)
  assert.eq(marks.map(it => it.value).join(), "「」：" * 5)
  let colons = marks.filter(it => it.value == "：").map(it => it.location().position())
  // 两条贡献与两个四字技能分类的标点必须排在同一列。
  for i in range(3) {
    assert.eq(colons.at(i).x, colons.at(i + 1).x)
  }
  // 五字分类和冒号仍在同一行，不能挤占正文。
  let colon = colons.last()
  assert.eq(colon.y, y(<long-label>))
  assert(colon.x < x(<long-start>))
  assert.eq(query(heading.where(level: 3)).len(), 13)
  assert.eq(query(link).len(), 2)
  // 旧版项目的两处重点、两条贡献、三项成果、两处摘要标签和三个技能分类。
  assert.eq(query(strong).len(), 12 * 2 + 2 + 3 + 2 + 3)
  assert.eq(query(highlight).len(), 0)
}
