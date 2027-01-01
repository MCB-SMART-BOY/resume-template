// 沿用原稿的配色与字体，字号按信息层级设置。
#let indigo = rgb("#5a67d8")
#let light = rgb("#667eea")
#let pale = rgb("#ebf4ff")
#let ink = rgb("#2d3748")
#let body-color = rgb("#3a3a3a")
#let muted = rgb("#5a6573")
#let rule = rgb("#eaecef")

#let section-rule = rgb("#cacfea")
#let code-border = rgb("#dfe3f7")
#let code-background = rgb("#f6f7fc")

#let grid-step = 15pt
#let grid-weight = 0.375pt
#let paper = rgb("#fffffd")
#let grid-color = rgb("#eff0f7")

#let latin = regex("[\\u{0000}-\\u{024f}]")
#let cjk-sans = "Source Han Sans"
#let cjk-serif = "Source Han Serif SC"
#let latin-mono = "JetBrains Mono"
#let mono = "Maple Mono"
#let sans = (latin-mono, cjk-sans)
#let serif = ((name: latin-mono, covers: latin), cjk-serif)
#let intro-font = ((name: mono, covers: latin), cjk-sans)
#let date-font = ((name: mono, covers: regex("[a-zA-Z0-9. /–-]")), cjk-serif)
#let icons = "Lapis CV Icon"

#let default-size = 8.25pt
#let small-size = 7.5pt
#let name-size = 16.5pt
#let section-size = 11pt
#let entry-size = 9.75pt

// 页首摘要、教育、技能和项目贡献使用相同的缩进和标签列。
#let margins = 7.5mm
#let tab-stop = default-size
#let content-inset = 2 * tab-stop
#let label-width = 6.75em
#let label-gap = 2mm
