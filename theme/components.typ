#import "styles.typ": *

// 工程方法用墨色标注，靛蓝用于短标题、成果和链接。
#let key(body) = text(font: sans, weight: "bold", fill: ink, body)

#let brief(body) = text(font: intro-font, fill: ink, body)

#let tech = key
#let result = strong

#let note(body) = text(size: default-size, weight: "regular", fill: muted, body)

// 短标题与冒号保持在同一行。收紧全角标点的留白，括号比标题浅一档。
#let lead(body, offset: -0.35em) = box({
  let mark(s) = text(font: cjk-sans, weight: "regular", fill: indigo.transparentize(40%), s)
  h(offset)
  mark("「")
  // 旧版摘要与教育标签自带冒号，统一在右引号后排一次。
  strong({
    show regex("[:：]$"): []
    body
  })
  mark("」")
  h(-0.45em)
  text(fill: body-color, "：")
  h(-0.4em)
})

// 图标与 Maple Mono 联系方式共用一条基线。
#let contact(kind, value, url: none) = {
  let glyph = (
    phone: "\u{e60f}", email: "\u{e7ca}", github: "\u{e799}",
    link: "\u{e69c}", location: "\u{e8ae}", linkedin: "\u{e6b3}",
  ).at(kind, default: kind)
  box({
    text(font: icons, size: default-size, fill: light, baseline: -0.35pt, glyph)
    h(0.8mm)
    text(font: mono, size: default-size, fill: muted,
      if url == none { value } else { link(url, value) })
  })
}

#let section(title, english, aside: none, ..args) = {
  heading(level: 2, {
    title
    if english != none {
      h(10pt)
      text(size: small-size, weight: "regular", tracking: 0.75pt, fill: muted, english)
    }
    if aside != none {
      h(1fr)
      text(size: default-size, weight: "regular", fill: muted, tracking: 0pt, aside)
    }
  })
  if args.pos().len() > 0 {
    block(inset: (left: content-inset), args.pos().join())
  }
}

// 整枚标签换行。无标签名前缀时只显示关键词。
#let tags(label: "技术栈", above: 2.5mm, ..items) = {
  if items.pos().len() == 0 { return }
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
      items.pos().map(item => box(
        fill: if labeled { white } else { pale }, radius: 1.8pt, inset: (x: 0.58em, y: 0.22em),
        text(fill: indigo, item),
      )).join(h(0.55em, weak: true))
    },
  )
}

// 页首摘要、教育、技能和项目贡献共用标签列，说明文字自然换行并保持列对齐。
#let rows(items, label, align: horizon, row-gutter: 0pt) = grid(
  columns: (label-width, 1fr), column-gutter: label-gap, row-gutter: row-gutter, align: align,
  ..items.map(pair => {
    if type(pair) == array {
      (label(pair.first()), pair.last())
    } else {
      // 兼容旧版没有标签的整行摘要。
      grid.cell(colspan: 2, pad(left: tab-stop, pair))
    }
  }).flatten(),
)

// 左括号占用原有缩进，让各栏标题文字保持相同的左缩进。
#let lead-cell(label, y: 0pt) = block(
  inset: (y: y, right: -label-gap),
  lead(label, offset: tab-stop - 1em),
)

#let details(..items) = rows(items.pos(), lead-cell)
#let skills(..items) = rows(items.pos(), lead-cell.with(y: 0.085em))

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
    above: 0.45mm, below: 2.5mm,
    rows(items, topic, align: top, row-gutter: 0.4mm),
  )
}

// 日期可省略，也兼容旧版 entry("项目", "日期", tech: (...))。
#let entry(title: none, subtitle: none, role: none, intro: none, date: none, tech: (), ..args) = {
  let rest = args.pos()
  if title == none {
    title = rest.remove(0)
    if rest.len() > 0 { date = rest.remove(0) }
  }
  let body = rest.join()
  let label = if type(title) == array {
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
  heading(level: 3, {
    label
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

// 页首摘要与其他需要浅色衬底的内容块。
#let stripe(body, left: tab-stop, y: 1mm, gap: 0pt) = block(
  width: 100%, inset: (y: y, left: left, right: 2mm),
  fill: pale, stroke: (left: 2.25pt + light), outset: (left: -1.125pt, y: -gap / 2),
  body,
)

#let award(item) = {
  if type(item) != array { return item }
  grid(
    columns: (4.8em, 1fr),
    text(font: ((name: mono, covers: latin), cjk-serif), fill: muted, item.first()),
    item.last(),
  )
}

#let awards(single-column: false, ..items) = grid(
  columns: if single-column { (1fr,) } else { (1fr, 1fr) },
  column-gutter: 2em, row-gutter: 0.5mm, ..items.pos().map(award),
)

#let project(name, url, body) = block(
  width: 100%, breakable: false, below: 1mm, inset: (bottom: 0.8mm),
  stroke: (bottom: 0.45pt + rule),
  layout(size => {
    let title = text(font: mono, link(url, name))
    let width = calc.min(calc.max(measure(title).width + 2mm, 34.5mm), size.width * 0.45)
    grid(columns: (width, 1fr), title, body)
  }),
)
