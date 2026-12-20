From: Ceyx specification author (through the maintainer)
To: Mergus specification author
Subject: The same four screen widths for the screens of Mergus

Context
- Mergus will have screens of its own (`spec/ui/experience.md`, phase 0.10), and some of them
  will be mounted inside Ceyx (Ceyx 0.17.0, host). A person moves between them in one frame.
- MG-REQ-1426 asks for speed, WCAG 2.2 AA, states with color, icon and text, a table
  alternative to the graph and full use by keyboard. It says nothing about the width of the
  screen: phone, tablet, laptop, desktop and large screens.
- Ceyx fixes four widths, in CSS px (DSG-5.6): narrow under 640, medium 640 to 1023,
  computer 1024 to 1439, wide 1440 or more. A width only rearranges; it never removes a
  function.

Request
1. Add to MG-REQ-1426, or to a requirement of its own, the same four widths with the same
   rule: a width only rearranges and never removes a function.
2. Say which screens of Mergus are built first for the computer width, and what a person can
   still do on a phone with each (at least see, search and approve).
3. Take the widths as design tokens (`breakpoint`), as Ceyx does, so that a mounted screen
   and the frame around it change layout at the same widths.

Answer wanted
- Accepted as asked, accepted with changes (which), or not accepted (why).
