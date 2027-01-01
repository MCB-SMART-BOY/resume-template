#let source = if "use-package" in sys.inputs {
  sys.inputs.at("resume-template")
} else {
  "../resume.typ"
}
#import source: (
  resume, section, entry, contact, tags, project, details, skills, awards, brief, tech, result,
)

#let last-contact = contact("location", "上海")

#show regex("[「」：:]"): it => [#metadata(it.text)<lead-punctuation>#it]
#show: resume.with(
  name: "八爪猫",
  body-size: 8.5pt,
  role: "开源平台工程师 / 深海全栈开发 / 八触手协作",
  // 新写法只填标题，旧版手写的全角或半角冒号也应只排一次。
  summary: (
    ([#metadata(0)<summary-label>技术方向：], [#metadata(0)<summary-text>#tech[OctoStudio] 平台维护者]),
    ([#metadata(0)<result-label>开源成果], [#metadata(0)<result-text>发布 #result[8 个版本]]),
  ),
  contacts: (
    contact("phone", "(+00) 888-8888"),
    contact("email", "octocat.long.address@example.org"),
    contact("github", "octocat-developer", url: "https://example.org"),
    [#metadata(0)<contact-start>#last-contact],
  ),
)

#metadata(0)<legacy-start>
#section("开源项目", "OPEN SOURCE")
#project("OctoStudio", "https://example.org/studio")[开源协作平台。]
#tags(label: none, "Octo.js", "Octolang", "GitHub API", "D3.js", "WebSocket", "OctoScript",
  "Sonar Charts", "TentacleDB", "GitHub Actions", "持续交付", "可观测性")

#for i in range(12) [
  #entry("项目 " + str(i), "2012.07 - 至今", tech: ("Octolang", "ReefDB", "Git"))

  + *事件总线*：#("设计八通道消息路由，让 8 条触手可独立处理任务。" * 3)
  + *快速交付*：缩短部署所需时间。
]

#metadata(0)<legacy-end>

// 行尾加零宽盒，避免排版引擎将末尾的坐标标记移到下一行。
#section([#metadata(0)<section-start>项目经历], none)[
  #entry(
    title: [#metadata(0)<title-start>观测台#metadata(0)<title-end>],
    subtitle: [#metadata(0)<subtitle-start>开源活动分析],
    role: [#metadata(0)<role-start>项目负责人#metadata(0)<role-end>#box(width: 0pt)],
    intro: [#metadata(0)<intro-start>汇总各站点的观测记录。],
  )[
    / #metadata(0)<point-start>历史查询: #metadata(0)<point-text>按#metadata(0)<first-line>站点查询历史记录。#linebreak()按#metadata(0)<continuation>日期筛选。
    / #metadata(0)<next-start>离线缓存: #metadata(0)<next-text>断网后从本地缓存中读取。

    - #metadata(0)<plain-start>本地保存原始数据。
    - #metadata(0)<plain-next>可导出采样记录。

    + #metadata(0)<step-start>先选择站点。
    + #metadata(0)<step-next>再导出记录。
  ]

  #entry(
    title: ([海洋观测站], [数据组]),
    role: [#metadata(0)<dated-role>实习生],
    date: [#metadata(0)<date-start>2011.06 – 2011.09#metadata(0)<date-end>#box(width: 0pt)],
  )
]

#section([教育背景#metadata(0)<education-title>], "EDUCATION",
  aside: [#metadata(0)<education-aside>软件工程本科#h(1em)2008.02 – 2012.06#metadata(0)<education-end>#box(width: 0pt)],
)[
  #details(
    ([#metadata(0)<course-label>主修课程], [#metadata(0)<course-start>数据库系统]),
    ([#metadata(0)<practice-label>课外实践:], [#metadata(0)<practice-start>维护开源工具。]),
  )
]

#section("技术能力", none)[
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
  let right-edge = page.width - page.margin.length
  assert(calc.abs(end - right-edge) < 0.01pt)
  // 项目说明紧跟标题，身份和日期共用右侧，教育信息也对齐右页边距。
  for (start, next) in (
    (<title-end>, <subtitle-start>), (<subtitle-start>, <role-start>),
    (<dated-role>, <date-start>), (<education-title>, <education-aside>),
  ) {
    assert(x(start) < x(next))
    assert.eq(y(start), y(next))
  }
  for mark in (<role-end>, <date-end>, <education-end>) {
    assert(calc.abs(x(mark) - right-edge) < 0.01pt)
  }
  for label in (
    <summary-label>, <result-label>, <course-label>, <practice-label>,
    <point-start>, <next-start>, <long-label>,
  ) {
    assert.eq(x(label), x(<skill-label>))
  }
  for body in (
    <summary-text>, <result-text>, <course-start>, <practice-start>,
    <point-text>, <next-text>, <long-start>,
  ) {
    assert.eq(x(body), x(<skill-start>))
  }
  assert(x(<section-start>) < x(<title-start>))
  assert.eq(x(<title-start>), x(<intro-start>))
  assert(x(<point-start>) > x(<intro-start>))
  // 两行都在「按」字后取坐标，避免换行处的零宽标记停留在上一行。
  assert.eq(x(<first-line>), x(<continuation>))
  assert.eq(y(<point-start>), y(<first-line>))
  assert(y(<first-line>) < y(<continuation>))
  // 普通并列项和有先后次序的步骤仍保留各自的标记缩进。
  assert(x(<plain-start>) > x(<intro-start>))
  assert.eq(x(<plain-start>), x(<plain-next>))
  assert(x(<step-start>) > x(<intro-start>))
  assert.eq(x(<step-start>), x(<step-next>))
  // 旧版项目的普通冒号不属于短标题。
  let punctuation = selector(<lead-punctuation>)
  let marks = query(punctuation.before(<legacy-start>)) + query(punctuation.after(<legacy-end>))
  assert.eq(marks.map(it => it.value).join(), "「」：" * 9)
  let colons = marks.filter(it => it.value == "：").map(it => it.location().position())
  // 页首、教育、项目和技能的四字短标题共用同一列冒号。
  for colon in colons.slice(0, -1) {
    assert.eq(colon.x, colons.first().x)
  }
  // 五字分类和冒号仍在同一行，不能挤占正文。
  let colon = colons.last()
  assert.eq(colon.y, y(<long-label>))
  assert(colon.x < x(<long-start>))
  assert.eq(query(heading.where(level: 3)).len(), 14)
  assert.eq(query(link).len(), 2)
  // 旧版项目每项两处重点、三项成果及九个短标题。
  assert.eq(query(strong).len(), 12 * 2 + 3 + 9)
  assert.eq(query(highlight).len(), 0)
}
