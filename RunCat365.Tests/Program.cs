// Copyright 2025 Takuto Nakamura
//
//    Licensed under the Apache License, Version 2.0 (the "License");
//    you may not use this file except in compliance with the License.
//    You may obtain a copy of the License at
//
//        http://www.apache.org/licenses/LICENSE-2.0
//
//    Unless required by applicable law or agreed to in writing, software
//    distributed under the License is distributed on an "AS IS" BASIS,
//    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//    See the License for the specific language governing permissions and
//    limitations under the License.

using RunCat365;
using System.Diagnostics;
using System.Drawing;
using System.Text.Json;

foreach (var limit in Enum.GetValues<FPSMaxLimit>())
{
    var intervals = Enumerable.Range(0, 101).Select(load => limit.GetFrameInterval(load)).ToList();
    Check(intervals.Zip(intervals.Skip(1)).All(pair => pair.Second < pair.First), $"{limit} gets faster with every 1% of load");
    Check(Math.Abs(1000f / intervals[100] - 40f * limit.GetRate()) < 0.01f, $"{limit} reaches its limit at 100%");
}

var detector = new HighCPUDetector();
Check(CountAlerts(95, 29) == 0, "No alert before 30 high samples");
Check(CountAlerts(95, 60) == 1, "One alert per high load episode");
Check(CountAlerts(80, 5) + CountAlerts(95, 60) == 0, "A small dip does not alert again");
Check(CountAlerts(60, 5) + CountAlerts(95, 60) == 1, "Alerts again after recovering");

var tooltip = string.Join("\n", "CPU: 100.0%", "GPU: 100.0%", "Memory: 100%", "Network: ↑1023.99 KB/s ↓1023.99 KB/s", "Top Process: chrome 100.0%");
Check(ContextMenuManager.FitNotifyIconText(tooltip) == tooltip, $"A full tooltip fits: {tooltip.Length} characters");
Check(ContextMenuManager.FitNotifyIconText($"{tooltip}\n152.3°F · CPU 12000  GPU 12000 RPM") == tooltip, "An overflowing tooltip drops whole lines");

var testRoot = Directory.CreateTempSubdirectory("RunCat365Tests").FullName;
var runnersPath = Path.Combine(testRoot, "app", "CustomRunners");
var profilesPath = Path.Combine(runnersPath, "profiles.json");
var outsideFile = Path.Combine(testRoot, "outside.txt");
File.WriteAllText(outsideFile, "keep");
List<Bitmap> frames = [new Bitmap(16, 16), new Bitmap(16, 16)];

var runners = new CustomRunnerRepository(runnersPath);
Check(runners.Save("..", frames) && runners.Delete("..") && Directory.Exists(runnersPath), "Deleting a runner named \"..\" stays inside its own folder");
runners = new CustomRunnerRepository(runnersPath);
Check(runners.Save("a?b", frames) && runners.Exists("a*b"), "Names that share a folder count as the same runner");
Check(runners.Save("open", frames) && TrySave("open", runners.LoadFrames("open")) && runners.LoadFrames("open").Count == 2, "A runner that is open can be saved again");
using (File.Open(profilesPath, FileMode.Open, FileAccess.Read, FileShare.None))
{
    Check(!TrySave("open", frames), "A blocked save reports failure");
}
Check(new CustomRunnerRepository(runnersPath).LoadFrames("open").Count == 2, "A failed save keeps the old runner");
File.WriteAllText(profilesPath, JsonSerializer.Serialize(new[] { new { name = "tampered", frameFileNames = new[] { outsideFile } } }));
runners = new CustomRunnerRepository(runnersPath);
runners.Delete("tampered");
Check(File.Exists(outsideFile), "A tampered profile cannot delete files elsewhere");
File.WriteAllText(profilesPath, """[null, {"name": null}, {"name": "empty", "frameFileNames": null}, {"name": "good", "frameFileNames": ["frame_0.png"]}]""");
Check(CanFind("good"), "Broken profile entries are skipped");
Directory.Delete(testRoot, true);

var storageRepository = new StorageRepository();
storageRepository.Update();
var driveLetters = storageRepository.Get().Select(info => info.DriveLetter).ToList();
Check(driveLetters.Contains(Environment.SystemDirectory[..1]), $"Lists the drives: {string.Join(", ", driveLetters)}");

var fanRepository = new FanRepository();
fanRepository.Update();
var fanInfo = fanRepository.Get();
Check(fanInfo is null || fanInfo.Value.CPUFanSpeed is null or (>= 0 and < 20000), $"Fan speed is plausible or unavailable: {fanInfo?.GetText() ?? "unavailable"}");

var processRepository = new ProcessRepository();
processRepository.Update();
Check(processRepository.Get() is null, "No top process before a second sample");
var cpuRepository = new CPURepository();
using var self = Process.GetCurrentProcess();
var ownCPUTime = self.TotalProcessorTime;
var stopwatch = Stopwatch.StartNew();
Parallel.For(0, Environment.ProcessorCount / 2, new() { MaxDegreeOfParallelism = Environment.ProcessorCount / 2 }, _ =>
{
    while (stopwatch.ElapsedMilliseconds < 1500) { }
});
processRepository.Update();
cpuRepository.Update();
self.Refresh();
var ownLoad = 100 * (self.TotalProcessorTime - ownCPUTime) / stopwatch.Elapsed / Environment.ProcessorCount;
var cpuInfo = cpuRepository.Get();
Check(cpuInfo.Total is > 45 and <= 100, $"Total CPU includes the test load: {cpuInfo.Total:f1}%");
var topProcess = processRepository.Get();
Check(topProcess?.Load > ownLoad - 3, $"Finds the busiest process: {topProcess?.Name} {topProcess?.Load:f1}%, this test {ownLoad:f1}%");
Check(topProcess?.Name != self.ProcessName || Math.Abs(topProcess.Value.Load - ownLoad) < 3, "Matches the load Windows reports for this test");

Console.WriteLine("All checks passed");

int CountAlerts(float load, int sampleCount)
{
    return Enumerable.Range(0, sampleCount).Count(_ => detector.Update(load));
}

bool TrySave(string name, List<Bitmap> loadedFrames)
{
    try { return runners.Save(name, loadedFrames); }
    catch (Exception exception) { Console.WriteLine($"   threw {exception.GetType().Name}: {exception.Message}"); return false; }
}

bool CanFind(string name)
{
    try { return new CustomRunnerRepository(runnersPath).GetByName(name) is not null; }
    catch (Exception exception) { Console.WriteLine($"   threw {exception.GetType().Name}"); return false; }
}

static void Check(bool condition, string description)
{
    if (!condition) throw new InvalidOperationException($"FAILED: {description}");
    Console.WriteLine($"ok: {description}");
}
