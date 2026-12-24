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

using Microsoft.Win32.SafeHandles;
using RunCat365.Properties;
using System.Runtime.InteropServices;

namespace RunCat365
{
    struct FanInfo
    {
        internal int? CPUFanSpeed { get; set; }
        internal int? GPUFanSpeed { get; set; }
    }

    internal static class FanInfoExtension
    {
        internal static string GetText(this FanInfo fanInfo)
        {
            string?[] speeds = [
                fanInfo.CPUFanSpeed is int cpuFanSpeed ? $"{Strings.SystemInfo_CPU} {cpuFanSpeed}" : null,
                fanInfo.GPUFanSpeed is int gpuFanSpeed ? $"{Strings.SystemInfo_GPU} {gpuFanSpeed}" : null
            ];
            return $"{string.Join("  ", speeds.OfType<string>())} RPM";
        }

        internal static SystemInfoRow ToRow(this FanInfo fanInfo)
        {
            return new(Strings.SystemInfo_Fans, fanInfo.GetText());
        }
    }

    internal partial class FanRepository
    {
        private const string ASUS_DRIVER_PATH = @"\\.\ATKACPI";
        private const uint ASUS_DRIVER_CONTROL_CODE = 0x0022240C;
        private const uint READ_DEVICE_STATUS = 0x53545344;
        private const uint CPU_FAN_DEVICE_ID = 0x00110013;
        private const uint GPU_FAN_DEVICE_ID = 0x00110014;
        private const uint DEVICE_PRESENT = 1;
        private const int SPEED_UNIT = 100;
        private readonly SafeFileHandle? driver = TryOpenDriver();
        private FanInfo? fanInfo;

        internal void Update()
        {
            if (driver is null) return;
            var cpuFanSpeed = ReadSpeed(driver, CPU_FAN_DEVICE_ID);
            var gpuFanSpeed = ReadSpeed(driver, GPU_FAN_DEVICE_ID);
            fanInfo = cpuFanSpeed is null && gpuFanSpeed is null
                ? null
                : new FanInfo { CPUFanSpeed = cpuFanSpeed, GPUFanSpeed = gpuFanSpeed };
        }

        internal FanInfo? Get()
        {
            return fanInfo;
        }

        private static SafeFileHandle? TryOpenDriver()
        {
            try
            {
                return File.OpenHandle(ASUS_DRIVER_PATH, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
            }
            catch (Exception exception) when (exception is IOException or UnauthorizedAccessException or NotSupportedException)
            {
                return null;
            }
        }

        private static int? ReadSpeed(SafeFileHandle driver, uint deviceID)
        {
            uint[] input = [READ_DEVICE_STATUS, 2 * sizeof(uint), deviceID, 0];
            var output = new uint[4];
            var isSuccess = DeviceIoControl(
                driver,
                ASUS_DRIVER_CONTROL_CODE,
                input,
                input.Length * sizeof(uint),
                output,
                output.Length * sizeof(uint),
                out _,
                0
            );
            var status = output[0];
            return isSuccess && status >> 16 == DEVICE_PRESENT ? (int)(status & 0xFFFF) * SPEED_UNIT : null;
        }

        [LibraryImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static partial bool DeviceIoControl(
            SafeFileHandle device,
            uint controlCode,
            [In] uint[] input,
            int inputSize,
            [In, Out] uint[] output,
            int outputSize,
            out int returnedSize,
            nint overlapped
        );
    }
}
