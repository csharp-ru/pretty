# Launcher experiment

Keep the current package until a replacement passes all six install and behavior tests.
The smoke jobs measure a warm single-file check, including process startup, after a warm-up.
They rotate three commands on the same runner and log 11 samples in milliseconds per command.

- sdk runs dotnet pretty through the SDK.
- shim runs the installed dotnet-pretty command with the managed launcher.
- native runs the packaged Rust binary directly.

Compare within one job. The differences include process creation and runtime initialization.
No performance threshold applies to these exploratory samples. The direct executable path
inside the tool store is a test detail, not a supported user interface.

The [.NET SDK packaging guide](https://learn.microsoft.com/dotnet/core/tools/rid-specific-tools)
describes RID-specific tools and Native AOT. A native launcher can remove the managed
launcher runtime dependency, but cannot remove the dotnet command itself from the SDK path.
AOT would still start the Rust child process in our current design. RID-specific packages
also require a pointer package, coordinated versioning, and a per-platform packaging matrix.

Before changing distribution, prototype a native entry point in an isolated local feed.
Check Unix executable permissions, Windows command discovery, paths with spaces, exit codes,
package sizes, cold and warm timings, and upgrade/rollback from the current package.
If the SDK route dominates, consider a direct native command for editors while keeping
dotnet pretty as the public command. Do not depend on undocumented tool-store paths in production.
