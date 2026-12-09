# Architecture

The crate is a deterministic planning core; persistence, user identity, and calendar/timezone conversion remain the responsibility of the integrating service.

## Scheduling model

- `ServiceTask` describes a service operation, required staff skill, duration in timeline minutes, deadline, priority, and prerequisite task IDs.
- `StaffWindow` grants one staff member a bounded interval and a set of skills.
- `schedule` validates the complete input before producing a plan. It rejects duplicate or malformed task data, unknown/self/duplicate dependencies, dependency cycles, invalid windows, and overlapping windows for an individual.
- Ready tasks are considered by earliest deadline, then descending priority, then task ID. A task's release time is the latest completion time among its prerequisites.
- For each qualified window, the planner finds the earliest gap that can fit the full duration without colliding with an existing assignment and still complete by the deadline. The earliest result wins, with staff ID as the stable tie-breaker.
- If a task cannot be placed, its dependents are marked `DependencyUnscheduled`; other work can continue. Remaining outcomes distinguish missing skill coverage from windows with insufficient time.

All time values are caller-provided integer minutes. Window intervals use `[start, end)` semantics, so an assignment ending exactly when another begins does not overlap.

## Guarantees and limits

Input availability windows for one staff member cannot overlap, preventing contradictory source availability. Planner reservations prevent assignments from overlapping inside valid windows. The planner is in-memory and does not lock staff calendars across concurrent callers; an application requiring live reservation guarantees must persist plans transactionally.

## Validation

Focused unit tests cover dependency ordering, deadline enforcement, parallel staff use, conflicting source windows, unavailable skills, blocked prerequisites, unknown dependencies, and cycles. CI runs formatting, Clippy, tests, and builds.
