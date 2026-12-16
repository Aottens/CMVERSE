# Research: a shared library, Planning Center, PowerPoint

Read 2026-12-16, a short round by the spec session itself: web search and the pages linked. In our own words. **(?)** marks
what no page confirmed.

## A library in OneDrive or Google Drive
- **OneDrive** keeps both files when two computers changed the same one, and puts the computer's name behind the
  [second](https://support.microsoft.com/en-us/onedrive/duplicate-files-in-onedrive). **Drive** [keeps both](https://support.google.com/drive/answer/13401938?hl=en)
  too. Neither can put two edits of one song together.
- Files can be **on demand**: there by name, not yet downloaded. On a Mac, Drive in *stream* mode gives nothing
  [offline](https://support.google.com/drive/answer/12178485) that was not opened or kept before.
- **A database file in such a folder is asking for damage:** SQLite [warns](https://sqlite.org/howtocorrupt.html) for copies made
  in the middle of a write and for its journal being moved apart from it. It does not name these services.
- ProPresenter: cloud folders [are not supported](https://support.renewedvision.com/hc/en-us/articles/360041588774) for its library.
- How fast a small file gets from one computer to the other, and what both services do with thousands of them: (?),
  SPK-04 measures it.

## Planning Center Services
- Its public [API description](https://api.planningcenteronline.com/services/v2/documentation) has what a service needs. A **plan** has items
  in order; an **item** has a kind, title, key, length, notes and its own *sequence*; a **song** has title, author,
  copyright and CCLI number; an **arrangement** has `lyrics`, a chord chart and a *sequence* of parts.
- A personal access token is for one's own organisation; a program for several churches uses
  [OAuth](https://github.com/planningcenter/developers) (read in a third party's guide). The limit on requests is in the headers of each answer.
- **ProPresenter** [imports a plan](https://support.renewedvision.com/hc/en-us/articles/4408670102419-Using-Planning-Center-with-ProPresenter) as a
  playlist, finds songs in its library by the same name, makes arrangements from the sequence, looks for changes now and
  then, and can cut the link so that the list can be edited freely.
- **Proclaim** users [lose](https://community.logos.com/discussion/246181/how-do-i-import-our-edited-songs-via-planning-center) edited lyrics
  to the next import.

## PowerPoint
- **ProPresenter** on a Mac [needs PowerPoint](https://support.renewedvision.com/hc/en-us/articles/360052171234-PowerPoint-and-ProPresenter-7)
  itself for a picture per slide, the text only, or text with objects. On Windows a picture per slide. No videos, no
  animations. A newer [native import](https://support.renewedvision.com/hc/en-us/articles/45377042213011-Importing-PowerPoint-files-Natively-within-ProPresenter) makes
  editable slides.
- A `.pptx` is a zip of XML, so titles, text, notes and pictures can be read without PowerPoint. Drawing it as PowerPoint
  does cannot. Keynote opens PowerPoint files, and may draw them a little differently (?).

## Borrowed
| Idea | From | Where |
| --- | --- | --- |
| A plan becomes the service; the sequence becomes the arrangement | ProPresenter | PCO-03, 06 |
| The library's text is never replaced by an import (what goes wrong elsewhere) | Proclaim | PCO-05 |
| PowerPoint as pictures or as text | ProPresenter | SVC-09, 10 |
