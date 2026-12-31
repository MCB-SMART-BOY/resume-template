#import "/resume.typ": resume

// 只选择一套资料。缺失的个人栏目不会用示例内容补齐。
#let personal = sys.inputs.at("personal", default: "false") == "true"
#let directory = if personal { "/personal/" } else { "/example/" }
#import (directory + "profile.typ"): profile

#let photo = if personal { sys.inputs.at("photo", default: none) } else { "/assets/avatar-example.svg" }
#let settings = (one-page: true, avatar: photo) + profile
#let sections = settings.remove("sections", default: ("education", "skills", "projects", "awards"))

#show: resume.with(..settings)
#for section in sections {
  include directory + section + ".typ"
}
