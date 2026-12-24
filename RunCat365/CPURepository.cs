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
using System.Runtime.InteropServices;

namespace RunCat365
{
    struct CPUInfo
    {
        internal float Total { get; set; }
        internal float User { get; set; }
        internal float Kernel { get; set; }
        internal float Idle { get; set; }
    }

    internal static class CPUInfoExtension
    {
        internal static string GetDescription(this CPUInfo cpuInfo)
        {
            return $"{Strings.SystemInfo_CPU}: {cpuInfo.Total:f1}%";
        }

        internal static List<string> GenerateIndicator(this CPUInfo cpuInfo)
        {
            var resultLines = new List<string>
            {
                TreeFormatter.CreateRoot($"{Strings.SystemInfo_CPU}: {cpuInfo.Total:f1}%"),
                TreeFormatter.CreateNode($"{Strings.SystemInfo_User}: {cpuInfo.User:f1}%", false),
                TreeFormatter.CreateNode($"{Strings.SystemInfo_Kernel}: {cpuInfo.Kernel:f1}%", false),
                TreeFormatter.CreateNode($"{Strings.SystemInfo_Available}: {cpuInfo.Idle:f1}%", true)
            };
            return resultLines;
        }
    }

    internal partial class CPURepository
    {
        private readonly List<CPUInfo> cpuInfoList = [];
        private const int CPU_INFO_LIST_LIMIT_SIZE = 5;
        private long lastIdleTime;
        private long lastKernelTime;
        private long lastUserTime;

        internal bool IsAvailable { get; }

        internal CPURepository()
        {
            IsAvailable = GetSystemTimes(out lastIdleTime, out lastKernelTime, out lastUserTime);
        }

        internal void Update()
        {
            if (!GetSystemTimes(out var idleTime, out var kernelTimeWithIdle, out var userTime)) return;
            var elapsedTime = (float)(kernelTimeWithIdle - lastKernelTime + userTime - lastUserTime);
            if (elapsedTime <= 0) return;

            var idle = 100f * (idleTime - lastIdleTime) / elapsedTime;
            var user = 100f * (userTime - lastUserTime) / elapsedTime;
            lastIdleTime = idleTime;
            lastKernelTime = kernelTimeWithIdle;
            lastUserTime = userTime;

            var cpuInfo = new CPUInfo
            {
                Total = Math.Max(0, 100 - idle),
                User = user,
                Kernel = Math.Max(0, 100 - idle - user),
                Idle = idle,
            };

            cpuInfoList.Add(cpuInfo);
            if (CPU_INFO_LIST_LIMIT_SIZE < cpuInfoList.Count)
            {
                cpuInfoList.RemoveAt(0);
            }
        }

        internal CPUInfo Get()
        {
            if (cpuInfoList.Count == 0) return new CPUInfo();

            return new CPUInfo
            {
                Total = cpuInfoList.Average(x => x.Total),
                User = cpuInfoList.Average(x => x.User),
                Kernel = cpuInfoList.Average(x => x.Kernel),
                Idle = cpuInfoList.Average(x => x.Idle)
            };
        }

        [LibraryImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static partial bool GetSystemTimes(out long idleTime, out long kernelTime, out long userTime);
    }
}
