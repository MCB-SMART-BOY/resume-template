#import "/resume.typ": resume, entry, section, skills, awards

#show: resume.with(grid-paper: false, one-page: true)

// 错误示例由 Rust 测试分别编译，检查诊断指向具体的输入。
#let case = sys.inputs.at("case", default: "valid")
#if case == "role" {
  entry(title: [标题], roel: [负责人])[正文]
} else if case == "section" {
  section("教育背景", none, asdie: [本科])[正文]
} else if case == "skills" {
  skills(([标签], [正文], [多余内容]))
} else if case == "skills-name" {
  skills(lable: [正文])
} else if case == "awards" {
  awards(("2026",))
} else if case == "title" {
  entry()
} else if case == "pages" {
  [第一页]
  pagebreak()
  [第二页]
} else [
  #entry([#metadata(0)<title>项目])[#metadata(0)<body>正文]
  #entry("附日期的项目", "2024 – 2026")[#metadata(0)<dated>正文]
  #entry(title: [项目], role: [#metadata(0)<role>负责人])[#metadata(0)<named>正文]
  #context {
    let pos(label) = query(label).first().location().position()
    for mark in (<body>, <dated>, <named>) {
      assert.eq(pos(mark).x, pos(<title>).x)
      assert(pos(mark).y > pos(<title>).y)
    }
    assert(pos(<role>).x > pos(<title>).x)
  }
]
