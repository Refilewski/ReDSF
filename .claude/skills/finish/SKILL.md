---
name: finish
description: Closes a task of ReDSF - documents, checks, memory, Discord. Only when the user types /finish.
disable-model-invocation: true
---

# Finish

Do these in order, skip what the task did not touch, and say at the end which ones were skipped.

1. The task's file in `docs/tasks/`: what is left, what was not checked, the user's verdict in their own words, one next step. Correct old sentences instead of adding a diary. Finished points go to `docs/DONE.md`, with how it is known. The line in `docs/TODO.md` only if its summary is no longer true.
2. The one document of the subject in `docs/`, if a fact in it changed. Names found in the program: `rebase/code/names.txt`.
3. A decision of the user that will bind later work: `docs/decisions.md`, with the date.
4. Own test results and working pictures to the Recycle Bin. Unclear files: ask.
5. `python tools/dev.py check`.
6. Show the user the list of changed files and ask for the commit, and for the push. Without a yes stop here and say that nothing was committed.
7. After a push: `python tools/redsf_bot.py`, look at the list, then `--send`; and one message about the task in `#whats-new-ai` (`docs/discord.md`, "The bot" and "The AI's channel"). No need to ask for each.
8. Memory: only a wish of the user that stands in no document.
9. Tell the user that the state is saved and that they can begin anew with `/clear`.
