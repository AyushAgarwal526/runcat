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

using System.Diagnostics;

namespace RunCat365
{
    internal abstract class InstancedPerformanceCounters
    {
        private Dictionary<string, CounterSample> lastSamples = [];

        protected abstract string CategoryName { get; }
        protected abstract string CounterName { get; }

        protected virtual bool ShouldIncludeInstance(string instanceName) => true;

        protected bool TryInitialize()
        {
            _ = ReadValues();
            return lastSamples.Count != 0;
        }

        internal List<float> ReadValues()
        {
            try
            {
                var category = new PerformanceCounterCategory(CategoryName).ReadCategory();
                var samples = category[CounterName]?.Values
                    .Cast<InstanceData>()
                    .Where(instance => ShouldIncludeInstance(instance.InstanceName))
                    .ToDictionary(instance => instance.InstanceName, instance => instance.Sample) ?? [];
                var values = samples
                    .Where(pair => lastSamples.ContainsKey(pair.Key))
                    .Select(pair => CounterSample.Calculate(lastSamples[pair.Key], pair.Value))
                    .ToList();
                lastSamples = samples;
                return values;
            }
            catch (Exception exception) when (IsExpectedCounterException(exception))
            {
                Debug.WriteLine($"{GetType().Name}.ReadValues failed: {exception.Message}");
                return [];
            }
        }

        private static bool IsExpectedCounterException(Exception exception)
        {
            return exception is InvalidOperationException
                or System.ComponentModel.Win32Exception
                or UnauthorizedAccessException;
        }
    }
}
