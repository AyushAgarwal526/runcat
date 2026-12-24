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

namespace RunCat365
{
    struct StorageInfo
    {
        internal string DriveLetter { get; set; }
        internal long TotalSize { get; set; }
        internal long UsedSpaceSize { get; set; }
    }

    internal static class StorageInfoExtension
    {
        internal static SystemInfoRow ToRow(this StorageInfo storageInfo)
        {
            var load = 100f * storageInfo.UsedSpaceSize / storageInfo.TotalSize;
            return new(string.Format(Strings.SystemInfo_Drive, storageInfo.DriveLetter), $"{load:f0}%", load);
        }
    }

    internal class StorageRepository
    {
        private readonly List<StorageInfo> storageInfoList = [];

        internal StorageRepository() { }

        internal void Update()
        {
            storageInfoList.Clear();
            foreach (var driveInfo in DriveInfo.GetDrives())
            {
                if (driveInfo.DriveType is not (DriveType.Fixed or DriveType.Removable)) continue;
                try
                {
                    if (!driveInfo.IsReady) continue;
                    storageInfoList.Add(new StorageInfo
                    {
                        DriveLetter = driveInfo.Name[..1],
                        TotalSize = driveInfo.TotalSize,
                        UsedSpaceSize = driveInfo.TotalSize - driveInfo.AvailableFreeSpace
                    });
                }
                catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
                {
                    Console.WriteLine($"Error: {ex.Message}");
                }
            }
        }

        internal List<StorageInfo> Get()
        {
            return storageInfoList;
        }
    }
}
