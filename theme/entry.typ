#import "styles.typ": *
#import "components.typ": positional, rows, lead-cell, brief

// 项目贡献使用 Typst 描述列表，长句换行时短标题始终对齐第一行。
#let contributions(it) = {
  set text(spacing: 80%)
  // 贡献标签用常规字重，正文里的成果仍按 strong 突出。
  let topic(body) = {
    show strong: it => text(font: sans, fill: indigo, weight: "regular", it.body)
    lead-cell(body)
  }
  let items = it.children.map(item => (item.term, item.description))
  block(
    above: spacing.list-above, below: spacing.contribution-below,
    rows(items, topic, align: top, row-gutter: spacing.row-gap),
  )
}

// 位置参数兼容 entry("项目", "日期")[正文]，单个内容块始终是正文。
#let entry-fields(title, date, args) = {
  let rest = positional(args, "entry")
  if title == none {
    assert(rest.len() > 0, message: "entry 缺少标题")
    title = rest.remove(0)
    if rest.len() > 1 or (rest.len() == 1 and type(rest.first()) == str) {
      assert(date == none, message: "entry 日期重复")
      date = rest.remove(0)
    }
  }
  assert(title != none, message: "entry 缺少标题")
  assert(rest.len() <= 1, message: "entry 只接受一个正文块")
  (title, date, rest.join())
}

#let entry-label(title) = {
  if type(title) == array {
    assert(title.len() > 0, message: "entry 缺少标题")
    title.first()
    for part in title.slice(1) {
      h(0.5em)
      text(size: 0.925em, weight: "regular", fill: ink, part)
    }
  } else if type(title) == str and title.contains(" - ") {
    let parts = title.split(" - ")
    parts.first()
    h(0.38em)
    text(size: 0.925em, weight: "regular", fill: ink, [\-#h(0.38em)#(parts.slice(1).join(" - "))])
  } else { title }
}

// 整枚标签换行。无标签名前缀时只显示关键词。
#let tags(label: "技术栈", above: 2.5mm, ..items) = {
  let items = positional(items, "tags")
  if items.len() == 0 { return }
  let labeled = label != none
  block(
    width: 100%, above: above, breakable: false, sticky: labeled,
    fill: if labeled { pale },
    inset: if labeled { (x: 2.5mm, y: 0.8mm) } else { 0pt },
    stroke: if labeled { (left: 2.25pt + light) },
    outset: if labeled { (left: -1.125pt) } else { 0pt },
    {
      set par(leading: 0.35em)
      set text(font: mono, size: 0.9em, top-edge: 0.92em, bottom-edge: -0.21em)
      if labeled {
        text(font: sans, weight: "bold", fill: muted, [#label：])
        h(0.5em, weak: true)
      }
      items.map(item => box(
        fill: if labeled { white } else { pale }, radius: 1.8pt, inset: (x: 0.58em, y: 0.22em),
        text(fill: indigo, item),
      )).join(h(0.55em, weak: true))
    },
  )
}

#let entry(title: none, subtitle: none, role: none, intro: none, date: none, tech: (), ..args) = {
  let (title, date, body) = entry-fields(title, date, args)
  heading(level: 3, {
    entry-label(title)
    if subtitle != none {
      h(0.5em)
      text(size: 0.9em, weight: "regular", fill: muted, [·#h(0.5em)#subtitle])
    }
    if role != none or date != none { h(1fr) }
    if role != none {
      text(size: 0.875em, weight: "regular", fill: ink, role)
      if date != none { h(0.85em) }
    }
    if date != none {
      text(font: date-font, weight: "regular", size: small-size, fill: muted, date)
    }
  })
  if tech.len() > 0 { tags(..tech) }
  if intro != none { block(sticky: true, brief(intro)) }
  show terms: contributions
  body
}

#let project(name, url, body) = block(
  width: 100%, breakable: false, below: 1mm, inset: (bottom: 0.8mm),
  stroke: (bottom: 0.45pt + rule),
  layout(size => {
    let title = text(font: mono, link(url, name))
    let width = calc.min(calc.max(measure(title).width + 2mm, 34.5mm), size.width * 0.45)
    grid(columns: (width, 1fr), title, body)
  }),
)
