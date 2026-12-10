# Spec Delta

## ADDED Requirements

### Requirement: Times read relative to now

Every timestamp the viewer shows SHALL read as a label relative to the present instead of an absolute date: `just now` under a minute; whole minutes under an hour (`8m ago`); whole hours under a day (`3h ago`); whole days under a week (`2d ago`); whole weeks under about a month (`3w ago`); whole months under a year (`5mo ago`); whole years beyond (`2y ago`). Each label SHALL carry the exact recorded time as a tooltip.

#### Scenario: Recent change reads in minutes

- **WHEN** a file's last change was recorded eight minutes before the page is shown
- **THEN** its time reads `8m ago`

#### Scenario: A change under a minute reads as just now

- **WHEN** a change was recorded less than a minute before the page is shown
- **THEN** its time reads `just now`

#### Scenario: Older ages step up the ladder

- **WHEN** a change was recorded three hours ago, then two days ago, then three weeks ago, then five months ago, then two years ago
- **THEN** its time reads `3h ago`, then `2d ago`, then `3w ago`, then `5mo ago`, then `2y ago`

#### Scenario: Ages are floored, not rounded up

- **WHEN** a change was recorded fifty-nine minutes ago
- **THEN** its time still reads `59m ago` rather than `1h ago`

#### Scenario: Every screen uses the relative label

- **WHEN** the Changes screen lists a file, the Files screen lists it, and its timeline is unfolded
- **THEN** the Changes row's time, the Files stamp, and each timeline row's time all read as relative labels

#### Scenario: The exact time stays reachable

- **WHEN** the user points at a relative label
- **THEN** a tooltip shows the exact recorded time

### Requirement: Relative time labels advance with the clock

While a screen is open, the viewer SHALL refresh its relative-time labels as time passes, so a label moves to its next value (for example `4m ago` to `5m ago`) without a new recorded change, a page reload, or user action, and without disturbing scroll position, row focus, or an unfolded timeline.

#### Scenario: A label advances with no new change

- **WHEN** a screen stays open with no newly recorded change
- **THEN** its relative-time labels advance as the clock moves, without a reload

#### Scenario: A label crosses a threshold on its own

- **WHEN** a label's age crosses a ladder boundary, such as fifty-nine minutes to sixty
- **THEN** the label changes to the next value without a reload or user action

#### Scenario: Refreshing leaves the list undisturbed

- **WHEN** the labels refresh on the timer
- **THEN** the scroll position, the focused row, and any unfolded timeline are unchanged
