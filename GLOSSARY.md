# Kintsugi

A personal tracker for competitive programming practice: it records submissions, resurfaces problems you failed, and shows weak topics.

## Language

### Practice

**Submission**:
One verdict on one problem from a judge, synced or logged by hand.
_Avoid_: Run, entry

**Attempt**:
A run of submissions to one problem with no gap over 4 hours.
_Avoid_: Try, session

**Failed**:
An attempt with no AC, or 2 or more wrong submissions before the AC, or one where you read the editorial.
_Avoid_: Wrong, lost

### Solving

**Suggestion**:
A problem you haven't solved yet, offered after the day's due reviews.
_Avoid_: Recommendation, pick

**Solution folder**:
The folder on your computer that holds your code and the **Sample tests** for one problem.
_Avoid_: Workspace, project

**Sample test**:
An input with its expected output, either from the problem page or written by you.
_Avoid_: Test case, example

**Local run**:
Running your code against a problem's **Sample tests** on your computer. It never changes a problem's state; only a **Submission** does.
_Avoid_: Test run, judge run

### Problem states

**Broken**:
A problem you failed and haven't cleanly re-solved since.
_Avoid_: Unsolved, failed problem

**Repaired**:
A **Broken** problem you later re-solved cleanly, at least 2 days after failing it. Shown in gold.
_Avoid_: Fixed, gold, solved

**Mastered**:
A problem re-solved cleanly at every step of the review ladder. It is no longer scheduled.
_Avoid_: Learned, done

**Retired**:
A problem you chose to skip. It is out of reviews but still counts in stats.
_Avoid_: Skipped, archived, hidden

### Review

**Review ladder**:
The gaps between re-solves: 3 days, then 10, 30 and 90.
_Avoid_: Schedule, intervals, spaced repetition

**Weak topic**:
A **Topic** where your estimated **Level** is clearly below your overall level, with at least 3 problems behind the estimate.
_Avoid_: Weak tag, weakness

### Topics

**Topic**:
A group of related judge tags, such as graphs for "dfs and similar" and "shortest paths". A problem can have several.
_Avoid_: Tag, category

**Level**:
The problem rating at which you are estimated to have an even chance of solving on the first attempt, worked out from your past first attempts. You have one overall and one per **Topic**.
_Avoid_: Rating, skill, elo

**Comfort ceiling**:
The highest 200-point rating band where you reliably solve problems cleanly on the first attempt.
_Avoid_: Max level, limit
