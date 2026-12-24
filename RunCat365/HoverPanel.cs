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

using System.Runtime.InteropServices;
using FormsTimer = System.Windows.Forms.Timer;

namespace RunCat365
{
    internal sealed partial class HoverPanel : ToolStripDropDown
    {
        private const int POLL_INTERVAL = 100;
        private const int MISSED_POLLS_TO_CLOSE = 2;
        private const int CURSOR_GAP = 16;
        private const int SCREEN_MARGIN = 8;
        private const int TASKBAR_HEIGHT = 48;
        private const uint GET_SCREEN_READER = 0x0046;
        private readonly FormsTimer pollTimer = new() { Interval = POLL_INTERVAL };
        private readonly SystemInfoMenuItem systemInfo = new();
        private Point lastIconCursorPosition;
        private long hoverStartedAt;
        private int missedPollCount;

        internal HoverPanel(NotifyIcon notifyIcon, ContextMenuStrip contextMenuStrip)
        {
            AutoClose = false;
            Font = contextMenuStrip.Font;
            Renderer = contextMenuStrip.Renderer;
            Items.Add(systemInfo);
            Opened += (sender, e) => ContextMenuRenderer.RoundCorners(this);
            pollTimer.Tick += (sender, e) => PollCursor();
            contextMenuStrip.Opening += (sender, e) => EndHover();
            notifyIcon.MouseDown += (sender, e) => EndHover();
            notifyIcon.MouseMove += (sender, e) =>
            {
                if (!contextMenuStrip.Visible && string.IsNullOrEmpty(notifyIcon.Text)) ContinueHover();
            };
        }

        internal void SetInfo(SystemInfoRow cpuRow, SystemInfoRow? topProcessRow, List<SystemInfoRow> rows)
        {
            systemInfo.SetInfo(cpuRow, topProcessRow, rows);
            if (Visible) Location = GetLocationNear(lastIconCursorPosition);
        }

        internal static bool IsScreenReaderRunning()
        {
            return SystemParametersInfo(GET_SCREEN_READER, 0, out var isRunning, 0) && isRunning != 0;
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing) pollTimer.Dispose();
            base.Dispose(disposing);
        }

        private void ContinueHover()
        {
            lastIconCursorPosition = Cursor.Position;
            missedPollCount = 0;
            if (pollTimer.Enabled) return;
            hoverStartedAt = Environment.TickCount64;
            pollTimer.Start();
        }

        private void EndHover()
        {
            pollTimer.Stop();
            Close();
        }

        private void PollCursor()
        {
            missedPollCount = Cursor.Position == lastIconCursorPosition ? 0 : missedPollCount + 1;
            if (MISSED_POLLS_TO_CLOSE <= missedPollCount)
            {
                EndHover();
            }
            else if (!Visible && systemInfo.HasInfo && SystemInformation.MouseHoverTime <= Environment.TickCount64 - hoverStartedAt)
            {
                Show(GetLocationNear(lastIconCursorPosition));
            }
        }

        private Point GetLocationNear(Point cursor)
        {
            var screen = Screen.FromPoint(cursor);
            var area = screen.WorkingArea;
            var gap = LogicalToDeviceUnits(CURSOR_GAP);
            var margin = LogicalToDeviceUnits(SCREEN_MARGIN);
            var size = GetPreferredSize(Size.Empty);
            var x = Math.Clamp(cursor.X - size.Width / 2, area.Left + margin, area.Right - size.Width - margin);
            var y = cursor.Y - size.Height - gap;
            if (y < area.Top) y = Math.Max(cursor.Y + gap, area.Top + margin);
            var bottom = Math.Min(area.Bottom, screen.Bounds.Bottom - LogicalToDeviceUnits(TASKBAR_HEIGHT)) - margin;
            return new Point(x, Math.Min(y, bottom - size.Height));
        }

        [LibraryImport("user32.dll", EntryPoint = "SystemParametersInfoW")]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static partial bool SystemParametersInfo(uint action, uint parameter, out int value, uint updateFlags);
    }
}
