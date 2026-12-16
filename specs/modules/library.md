# Module spec: the shared library (LIB)

Owner: `cmverse-core` (edits, joining), `cmverse-daemon` (the folder). Status: **approved** 2026-12-16 (SPC-01, #1).
Structure: ADR-002. How it is stored (LIB-03..06, 08) is phase 1, sharing it phase 2.
Research: `docs/research/sharing-and-planning.md`.

## Purpose
All songs and services in one place that everyone who prepares can reach from home, without a server: a folder in the
OneDrive or Google Drive a church already has. The media stay on the Mac at the venue.

## Definitions
- **Library folder:** an ordinary folder that another program keeps the same on all computers.
- **Own copy:** the database on each computer (ENG-09). Everything works from it.
- **Screens Mac:** the Mac that drives the screens. One per library; it holds the media.

## Criteria
- **LIB-01** **Any folder.** The user chooses a folder: OneDrive, Google Drive, another such service, or a shared disk.
  CMVERSE has no account with any of them and asks for none. Without a folder everything works on one computer.
- **LIB-02** **What is shared:** songs with their arrangements, services, layouts, looks and media cards (LIB-09). Not shared:
  media files, live state, outputs, routes and corrections, passwords and tokens.
- **LIB-03** **No file is ever written twice.** Each saved edit is a new small file with the whole song (or service, layout,
  look) in it, the edit it builds on, the time, and who made it on which computer. It is never changed after. So two
  computers never write the same file, and OneDrive or Drive has no conflict to solve. Tests `lib_03_…`.
- **LIB-04** **Never in the way.** The folder is read and written in the background. Search, editing and a service work from
  the own copy, also without internet, with the sync program stopped or the folder gone. Tests `lib_04_…`.
- **LIB-05** **Two edits of one song,** made apart: when they touch different parts or fields they are joined. Otherwise both
  are kept, the newest is used, and the song is marked until somebody has chosen, with the two side by side. No edit is
  ever lost. Tests `lib_05_…` with edits arriving in every order give the same song on every computer.
- **LIB-06** **Half a file** (still downloading, cut off, wrong checksum) is left alone until it is whole. A file that is not
  ours, or a copy a sync program made with another name, does no harm. Tests `lib_06_…`.
- **LIB-07** **Files on demand** are fetched by CMVERSE by itself. The Library page says how many are still to come and when
  the folder last changed, so that nobody leaves home with half a service.
- **LIB-08** **An emptied folder empties nothing.** Deleting a song is an edit (SNG-14). When the newest edit of something
  vanishes, it is put back from the own copy (older ones may be tidied, LIB-13); when more than one in ten of those goes at once, CMVERSE stops syncing and asks. Tests `lib_08_…`.
- **LIB-09** **Media cards.** The screens Mac shares a card per image and video: name, tags, length, size and a small
  picture of at most 40 kB. Elsewhere media are chosen by their card; the file itself never leaves the Mac. Tests
  `lib_09_…`.
- **LIB-10** **The inbox.** A picture, video, PDF or PowerPoint that someone adds at home goes into the folder `Inbox`. The
  screens Mac takes it into its media library, shares its card, and clears it from the inbox after 7 days. Until then the
  item says *not at the venue yet*, and *Ready?* (SVC-08) names it. Tests `lib_10_…`.
- **LIB-11** **During a service** edits from elsewhere are received and wait. The screens Mac shows who changed what, with
  *Take over* per item; nothing changes by itself between the first Go and the end of the service (ENG-02).
- **LIB-12** **Who may:** whoever can write in the folder. CMVERSE says so when it is set up. Every edit shows its maker, and
  an earlier version is put back with one click (SNG-12).
- **LIB-13** **Tidy.** The screens Mac removes old edits: the last 20 per song stay, and all of the last 90 days. 2 000 songs
  take less than 100 MB.
- **LIB-14** **Quick enough.** A new computer has 1 000 songs within 60 s after their files are there; an edit shows within
  10 s after the sync program brings it. What the programs themselves need is measured in SPK-04.
- **LIB-15** **Versions of CMVERSE** may differ. A file from a newer version is kept and shown as far as it is understood, and
  never written back with something missing. Tests `lib_15_…`.

## Not now
A server of our own, live editing of one song by two people at the same moment, rights per person.
