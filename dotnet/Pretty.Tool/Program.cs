using System.Diagnostics;
using System.Runtime.InteropServices;

var os = OperatingSystem.IsWindows() ? "win"
    : OperatingSystem.IsLinux() ? "linux"
    : OperatingSystem.IsMacOS() ? "osx"
    : null;
var arch = RuntimeInformation.ProcessArchitecture switch
{
    Architecture.X64 => "x64",
    Architecture.Arm64 => "arm64",
    _ => null,
};

if (os is null || arch is null)
{
    Console.Error.WriteLine("Pretty: unsupported operating system or architecture.");
    return 2;
}

var binary = Path.Combine(AppContext.BaseDirectory, "native", $"{os}-{arch}",
    OperatingSystem.IsWindows() ? "pretty.exe" : "pretty");

try
{
    if (!OperatingSystem.IsWindows())
    {
        File.SetUnixFileMode(binary, File.GetUnixFileMode(binary) | UnixFileMode.UserExecute);
    }

    var startInfo = new ProcessStartInfo(binary) { UseShellExecute = false };
    foreach (var arg in args)
    {
        startInfo.ArgumentList.Add(arg);
    }

    using var process = Process.Start(startInfo);
    if (process is null)
    {
        Console.Error.WriteLine("Pretty: failed to start native formatter.");
        return 2;
    }

    process.WaitForExit();
    return process.ExitCode;
}
catch (Exception error) when (error is IOException or UnauthorizedAccessException
    or System.ComponentModel.Win32Exception)
{
    Console.Error.WriteLine($"Pretty: {error.Message}");
    return 2;
}
