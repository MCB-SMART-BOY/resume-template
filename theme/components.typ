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

// 接受可变长度参数的组件也要拒绝拼错的字段。
#let positional(args, name) = {
  let unknown = args.named().keys()
  assert(unknown.len() == 0, message: name + " 不支持参数 " + unknown.join("、"))
  args.pos()
}

#let pair(item, name) = {
  assert(item.len() == 2, message: name + "需要恰好两项，收到 " + str(item.len()) + " 项")
  item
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
  let content = positional(args, "section")
  if content.len() > 0 {
    block(inset: (left: content-inset), content.join())
  }
}

// 页首摘要、教育、技能和项目贡献共用标签列，说明文字自然换行并保持列对齐。
#let rows(items, label, align: horizon, row-gutter: 0pt) = grid(
  columns: (label-width, 1fr), column-gutter: label-gap, row-gutter: row-gutter, align: align,
  ..items.map(row => {
    if type(row) == array {
      let (title, text) = pair(row, "短标题和正文")
      (label(title), text)
    } else {
      // 兼容旧版没有标签的整行摘要。
      grid.cell(colspan: 2, pad(left: tab-stop, row))
    }
  }).flatten(),
)

// 左括号占用原有缩进，让各栏标题文字保持相同的左缩进。
#let lead-cell(label, y: 0pt) = block(
  inset: (y: y, right: -label-gap),
  lead(label, offset: tab-stop - 1em),
)

#let details(..items) = rows(positional(items, "details"), lead-cell)
#let skills(..items) = rows(positional(items, "skills"), lead-cell.with(y: spacing.skill-inset))

// 页首摘要与其他需要浅色衬底的内容块。
#let stripe(body, left: tab-stop, y: 1mm, gap: 0pt) = block(
  width: 100%, inset: (y: y, left: left, right: 2mm),
  fill: pale, stroke: (left: 2.25pt + light), outset: (left: -1.125pt, y: -gap / 2),
  body,
)

#let award(item) = {
  if type(item) != array { return item }
  let (date, body) = pair(item, "日期和荣誉")
  grid(
    columns: (4.8em, 1fr),
    text(font: ((name: mono, covers: latin), cjk-serif), fill: muted, date),
    body,
  )
}

#let awards(single-column: false, ..items) = grid(
  columns: if single-column { (1fr,) } else { (1fr, 1fr) },
  column-gutter: 2em, row-gutter: spacing.awards-gap,
  ..positional(items, "awards").map(award),
)
