#import "/resume.typ": resume
#import "content/profile.typ": profile

#show: resume.with(..profile, one-page: true)

#include "content/education.typ"
#include "content/skills.typ"
#include "content/projects.typ"
#include "content/awards.typ"
