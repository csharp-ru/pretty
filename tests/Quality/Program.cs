using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using System.Diagnostics;
using System.Reflection;

var references = ((string)AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES")!)
    .Split(Path.PathSeparator).Select(path => MetadataReference.CreateFromFile(path)).ToArray();

(string[] Diagnostics, string Value) Compile(SyntaxTree tree)
{
    var compilation = CSharpCompilation.Create("Fixture" + Guid.NewGuid().ToString("N"),
        [tree], references, new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary));
    using var buffer = new MemoryStream();
    var result = compilation.Emit(buffer);
    if (!result.Success)
        throw new Exception(string.Join("\n", result.Diagnostics));
    var method = Assembly.Load(buffer.ToArray()).GetType("Fixture")!.GetMethod("Run")!;
    return (result.Diagnostics.Select(d => d.Id + ":" + d.GetMessage()).ToArray(),
        (string)method.Invoke(null, null)!);
}

bool Equivalent(string before, string after)
{
    var left = CSharpSyntaxTree.ParseText(before);
    var right = CSharpSyntaxTree.ParseText(after);
    static IEnumerable<(int, string)> Tokens(SyntaxTree tree) =>
        tree.GetRoot().DescendantTokens().Select(t => (t.RawKind, t.Text));
    static IEnumerable<string> Trivia(SyntaxTree tree) =>
        tree.GetRoot().DescendantTrivia().Where(t => !t.IsKind(SyntaxKind.WhitespaceTrivia)
            && !t.IsKind(SyntaxKind.EndOfLineTrivia)).Select(t => t.ToFullString());
    if (!left.IsEquivalentTo(right) || !Tokens(left).SequenceEqual(Tokens(right))
        || !Trivia(left).SequenceEqual(Trivia(right))) return false;
    var a = Compile(left);
    var b = Compile(right);
    return a.Diagnostics.SequenceEqual(b.Diagnostics) && a.Value == b.Value;
}

const string source = """"
using System.Runtime.CompilerServices;
public class Fixture
{
static string Capture(int value, [CallerArgumentExpression("value")] string expression = "",
[CallerLineNumber] int line = 0) => $"{value}:{expression}:{line}";
public static string Run()
{
// keep this comment
var raw = """
  line
  """;
return raw + Capture(1 + 2);
}
}
"""";
foreach (var mutation in new[] {
    source.Replace("1 + 2", "1 + 3"), source.Replace("1 + 2", "1+2"),
    source.Replace("return raw", "\nreturn raw"), source.Replace("keep", "drop") })
    if (Equivalent(source, mutation)) throw new Exception("Missed negative control");

var path = Path.Combine(Path.GetTempPath(), Guid.NewGuid() + ".cs");
try
{
    void Format(int expected)
    {
        using var process = Process.Start(new ProcessStartInfo(args[0]) {
            ArgumentList = { path }, UseShellExecute = false })!;
        process.WaitForExit();
        if (process.ExitCode != expected) throw new Exception($"Exit {process.ExitCode}");
    }
    foreach (var input in new[] { source, source.Replace("\n", "\r\n"),
        source.Replace("1 + 2", "System.Math.Max(1, 2)") })
    {
        File.WriteAllText(path, input);
        Format(0);
        var formatted = File.ReadAllText(path);
        if (input == formatted || !Equivalent(input, formatted))
            throw new Exception("Missing formatting or Roslyn mismatch");
        Format(0);
        if (File.ReadAllText(path) != formatted) throw new Exception("Non-idempotent");
    }
    foreach (var invalid in new[] { "class C {", "#if DEBUG\n#endif\n" })
    {
        File.WriteAllText(path, invalid);
        Format(2);
        if (File.ReadAllText(path) != invalid) throw new Exception("Invalid input overwritten");
    }
    Console.WriteLine("Roslyn checks and negative controls passed");
}
finally { File.Delete(path); }
