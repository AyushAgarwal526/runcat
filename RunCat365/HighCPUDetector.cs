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

namespace RunCat365
{
    internal class HighCPUDetector
    {
        private const float HIGH_LOAD_THRESHOLD = 90f;
        private const float RESET_THRESHOLD = 70f;
        private const int REQUIRED_SAMPLE_COUNT = 30;
        private int highLoadSampleCount;
        private bool hasNotified;

        internal bool Update(float load)
        {
            if (load < RESET_THRESHOLD) hasNotified = false;
            highLoadSampleCount = load < HIGH_LOAD_THRESHOLD ? 0 : highLoadSampleCount + 1;
            if (hasNotified || highLoadSampleCount < REQUIRED_SAMPLE_COUNT) return false;
            hasNotified = true;
            return true;
        }
    }
}
