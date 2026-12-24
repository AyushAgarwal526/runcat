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

using RunCat365.Properties;
using System.Diagnostics;
using System.Runtime.InteropServices;

namespace RunCat365
{
    struct ProcessInfo
    {
        internal string Name { get; set; }
        internal float Load { get; set; }
    }

    internal static class ProcessInfoExtension
    {
        internal static string GetDescription(this ProcessInfo processInfo)
        {
            return $"{Strings.SystemInfo_TopProcess}: {processInfo.Name} {processInfo.Load:f1}%";
        }

        internal static SystemInfoRow ToRow(this ProcessInfo processInfo)
        {
            return new(Strings.SystemInfo_TopProcess, $"{processInfo.Name} {processInfo.Load:f1}%");
        }
    }

    internal partial class ProcessRepository
    {
        private const int SYSTEM_PROCESS_INFORMATION_CLASS = 5;
        private const int STATUS_INFO_LENGTH_MISMATCH = unchecked((int)0xC0000004);
        private const int BUFFER_MARGIN = 65536;
        private byte[] buffer = new byte[1048576];
        private Dictionary<(nint ID, long CreateTime), long> lastCPUTimes = [];
        private long lastUpdate;
        private ProcessInfo? processInfo;

        internal void Update()
        {
            var processes = ReadProcesses();
            var now = Stopwatch.GetTimestamp();
            var elapsedTicks = Stopwatch.GetElapsedTime(lastUpdate, now).Ticks;

            processInfo = lastCPUTimes.Count == 0 || processes.Count == 0
                ? null
                : processes
                    .GroupBy(p => p.Name)
                    .Select(group => new ProcessInfo
                    {
                        Name = group.Key,
                        Load = 100f * group.Sum(p => p.CPUTime - lastCPUTimes.GetValueOrDefault(p.Key))
                            / (elapsedTicks * Environment.ProcessorCount)
                    })
                    .MaxBy(p => p.Load);

            lastCPUTimes = processes.ToDictionary(p => p.Key, p => p.CPUTime);
            lastUpdate = now;
        }

        internal ProcessInfo? Get()
        {
            return processInfo;
        }

        private unsafe List<((nint ID, long CreateTime) Key, string Name, long CPUTime)> ReadProcesses()
        {
            while (true)
            {
                uint requiredLength;
                fixed (byte* start = buffer)
                {
                    var status = NtQuerySystemInformation(
                        SYSTEM_PROCESS_INFORMATION_CLASS, start, (uint)buffer.Length, out requiredLength
                    );
                    if (0 <= status) return ParseProcesses(start);
                    if (status != STATUS_INFO_LENGTH_MISMATCH) return [];
                }
                buffer = new byte[requiredLength + BUFFER_MARGIN];
            }
        }

        private static unsafe List<((nint ID, long CreateTime) Key, string Name, long CPUTime)> ParseProcesses(byte* start)
        {
            var processes = new List<((nint ID, long CreateTime) Key, string Name, long CPUTime)>();
            var entry = (SystemProcessInformation*)start;
            while (true)
            {
                if (entry->UniqueProcessID != 0)
                {
                    var imageName = new string((char*)entry->ImageNameBuffer, 0, entry->ImageNameLength / sizeof(char));
                    processes.Add((
                        (entry->UniqueProcessID, entry->CreateTime),
                        Path.GetFileNameWithoutExtension(imageName),
                        entry->UserTime + entry->KernelTime
                    ));
                }
                if (entry->NextEntryOffset == 0) return processes;
                entry = (SystemProcessInformation*)((byte*)entry + entry->NextEntryOffset);
            }
        }

        [StructLayout(LayoutKind.Sequential)]
        internal struct SystemProcessInformation
        {
            public uint NextEntryOffset;
            public uint NumberOfThreads;
            public long WorkingSetPrivateSize;
            public uint HardFaultCount;
            public uint NumberOfThreadsHighWatermark;
            public ulong CycleTime;
            public long CreateTime;
            public long UserTime;
            public long KernelTime;
            public ushort ImageNameLength;
            public ushort ImageNameMaximumLength;
            public nint ImageNameBuffer;
            public int BasePriority;
            public nint UniqueProcessID;
        }

        [LibraryImport("ntdll.dll")]
        private static unsafe partial int NtQuerySystemInformation(
            int systemInformationClass, byte* systemInformation, uint systemInformationLength, out uint returnLength
        );
    }
}
