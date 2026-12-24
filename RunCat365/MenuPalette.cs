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
    internal readonly record struct MenuPalette(
        Color Background,
        Color Hover,
        Color Line,
        Color Text,
        Color MutedText,
        Color Warning
    )
    {
        private static readonly MenuPalette dark = new(
            Color.FromArgb(32, 32, 32),
            Color.FromArgb(52, 52, 52),
            Color.FromArgb(62, 62, 62),
            Color.FromArgb(243, 243, 243),
            Color.FromArgb(168, 168, 168),
            Color.FromArgb(255, 145, 80)
        );

        private static readonly MenuPalette light = new(
            Color.FromArgb(250, 250, 250),
            Color.FromArgb(234, 234, 234),
            Color.FromArgb(218, 218, 218),
            Color.FromArgb(27, 27, 27),
            Color.FromArgb(96, 96, 96),
            Color.FromArgb(196, 72, 0)
        );

        internal static Theme Theme => Application.IsDarkModeEnabled ? Theme.Dark : Theme.Light;

        internal static MenuPalette Current
        {
            get
            {
                if (SystemInformation.HighContrast)
                {
                    return new(
                        SystemColors.Menu,
                        SystemColors.Highlight,
                        SystemColors.GrayText,
                        SystemColors.MenuText,
                        SystemColors.MenuText,
                        SystemColors.MenuText
                    );
                }
                return Theme == Theme.Dark ? dark : light;
            }
        }
    }
}
