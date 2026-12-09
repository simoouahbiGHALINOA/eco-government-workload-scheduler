# ECO Government Workload Scheduler

Deterministic scheduling for public-service work, with service deadlines, prerequisite dependencies, staff skills and availability windows, and explicit conflict checks.

## What it does

- Validates unique task identifiers, dependencies, cycles, and staffing windows.
- Rejects overlapping availability windows for the same staff member.
- Schedules each task into the earliest qualified, conflict-free staff window that meets its deadline.
- Starts dependent work only after all prerequisites finish.
- Reports work blocked by failed dependencies, unavailable skills, or insufficient deadline capacity.
- Uses deadline order, priority, and stable identifiers to make choices reproducible.

Time values are integer minutes on a caller-defined timeline. The library does not assume a timezone or calendar; callers should translate local calendars to a consistent timeline before planning.

## Run

```sh
cargo run
```

## Validate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Library example

Call `schedule(&tasks, &staff_windows)` with `ServiceTask` values containing a service, skill, duration, deadline, priority, and prerequisite IDs, plus `StaffWindow` availability records. The result separates scheduled assignments from tasks that could not be placed and why.

See [architecture](docs/architecture.md) and the [project page](docs/index.html).
