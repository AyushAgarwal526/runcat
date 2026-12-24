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

using System.Drawing.Drawing2D;

namespace RunCat365
{
    internal readonly record struct SystemInfoRow(string Label, string Value, float? Load = null);

    internal class SystemInfoMenuItem : ToolStripItem
    {
        private const int PANEL_WIDTH = 216;
        private const int MENU_CHROME_WIDTH = 28;
        internal const int HORIZONTAL_PADDING = 12;
        private const int VERTICAL_PADDING = 8;
        private const int HEADER_HEIGHT = 44;
        private const int ROW_HEIGHT = 18;
        private const int SECTION_GAP = 6;
        private const int COLUMN_GAP = 8;
        private const int BAR_HEIGHT = 3;
        private const float HIGH_LOAD = 90f;
        private const float NUMBER_SCALE = 1.8f;
        private const string WIDEST_LOAD_TEXT = "100%";
        private const TextFormatFlags TEXT_FLAGS =
            TextFormatFlags.NoPadding | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine | TextFormatFlags.EndEllipsis;

        private SystemInfoRow cpuRow;
        private SystemInfoRow? topProcessRow;
        private List<SystemInfoRow> rows = [];

        internal SystemInfoMenuItem()
        {
            AccessibleRole = AccessibleRole.StaticText;
        }

        public override bool CanSelect => false;

        internal bool HasInfo => rows.Count != 0;

        internal void SetInfo(SystemInfoRow cpuRow, SystemInfoRow? topProcessRow, List<SystemInfoRow> rows)
        {
            var needsLayout = rows.Count != this.rows.Count;
            this.cpuRow = cpuRow;
            this.topProcessRow = topProcessRow;
            this.rows = rows;
            AccessibleName = string.Join(", ", rows.Prepend(cpuRow).Select(row => $"{row.Label} {row.Value}"));
            if (needsLayout) Owner?.PerformLayout();
            Owner?.Invalidate(new Rectangle(0, Bounds.Y, Owner.Width, Bounds.Height));
        }

        public override Size GetPreferredSize(Size constrainingSize)
        {
            var hasBothSections = rows.Any(row => row.Load is null) && rows.Any(row => row.Load is not null);
            var height = 2 * VERTICAL_PADDING + HEADER_HEIGHT + rows.Count * ROW_HEIGHT + (hasBothSections ? SECTION_GAP : 0);
            var width = Owner is ToolStripDropDownMenu ? PANEL_WIDTH - MENU_CHROME_WIDTH : PANEL_WIDTH;
            return new Size(ScaleToDPI(width), ScaleToDPI(height));
        }

        protected override void OnOwnerChanged(EventArgs e)
        {
            base.OnOwnerChanged(e);
            if (Owner is not null) Owner.Paint += (sender, e) => Draw(e.Graphics, Point.Empty);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            Draw(e.Graphics, Bounds.Location);
        }

        private void Draw(Graphics graphics, Point origin)
        {
            var palette = MenuPalette.Current;
            var padding = ScaleToDPI(HORIZONTAL_PADDING);
            var left = padding - origin.X;
            var width = Owner!.Width - 2 * padding;
            var top = Bounds.Y - origin.Y + ScaleToDPI(VERTICAL_PADDING);

            DrawHeader(graphics, palette, new Rectangle(left, top, width, ScaleToDPI(HEADER_HEIGHT)));
            top += ScaleToDPI(HEADER_HEIGHT);

            var labelWidth = rows
                .Where(row => row.Load is not null)
                .Select(row => MeasureWidth(graphics, row.Label, Font))
                .DefaultIfEmpty()
                .Max();
            var isLoadSection = true;
            foreach (var row in rows)
            {
                if (isLoadSection && row.Load is null)
                {
                    isLoadSection = false;
                    top += ScaleToDPI(SECTION_GAP);
                }
                var bounds = new Rectangle(left, top, width, ScaleToDPI(ROW_HEIGHT));
                DrawText(graphics, row.Label, palette.MutedText, bounds, TextFormatFlags.Left);
                if (row.Load is float load)
                {
                    DrawText(graphics, row.Value, palette.Text, bounds, TextFormatFlags.Right);
                    var barLeft = left + labelWidth + ScaleToDPI(COLUMN_GAP);
                    var barRight = bounds.Right - MeasureWidth(graphics, WIDEST_LOAD_TEXT, Font) - ScaleToDPI(COLUMN_GAP);
                    DrawBar(graphics, palette, load, barLeft, barRight, top + bounds.Height / 2);
                }
                else
                {
                    var valueLeft = left + MeasureWidth(graphics, row.Label, Font) + ScaleToDPI(COLUMN_GAP);
                    var valueBounds = Rectangle.FromLTRB(valueLeft, top, bounds.Right, bounds.Bottom);
                    DrawText(graphics, row.Value, palette.Text, valueBounds, TextFormatFlags.Right);
                }
                top += bounds.Height;
            }
        }

        private void DrawHeader(Graphics graphics, MenuPalette palette, Rectangle bounds)
        {
            using var numberFont = new Font(Font.FontFamily, Font.Size * NUMBER_SCALE, Font.Unit);
            var labelHeight = Font.Height;
            var labelBounds = new Rectangle(bounds.X, bounds.Y, bounds.Width, labelHeight);
            var numberBounds = new Rectangle(bounds.X, bounds.Y + labelHeight, bounds.Width, numberFont.Height);
            var load = cpuRow.Load ?? 0;
            var number = $"{load:f0}";
            var numberWidth = MeasureWidth(graphics, number, numberFont);
            var baselineOffset = GetAscent(numberFont) - GetAscent(Font);
            var unitBounds = new Rectangle(
                bounds.X + numberWidth + ScaleToDPI(2), numberBounds.Y + baselineOffset, bounds.Width, labelHeight
            );

            DrawText(graphics, cpuRow.Label, palette.MutedText, labelBounds, TextFormatFlags.Left);
            TextRenderer.DrawText(graphics, number, numberFont, numberBounds, load < HIGH_LOAD ? palette.Text : palette.Warning, TEXT_FLAGS);
            DrawText(graphics, "%", palette.MutedText, unitBounds, TextFormatFlags.Left);

            if (topProcessRow is not SystemInfoRow topProcess) return;
            var nameBounds = Rectangle.FromLTRB(
                unitBounds.X + MeasureWidth(graphics, "%", Font) + ScaleToDPI(COLUMN_GAP), unitBounds.Y, bounds.Right, unitBounds.Bottom
            );
            DrawText(graphics, topProcess.Label, palette.MutedText, labelBounds, TextFormatFlags.Right);
            DrawText(graphics, topProcess.Value, palette.Text, nameBounds, TextFormatFlags.Right);
        }

        private void DrawBar(Graphics graphics, MenuPalette palette, float load, int left, int right, int centerY)
        {
            var height = ScaleToDPI(BAR_HEIGHT);
            var track = Rectangle.FromLTRB(left, centerY - height / 2, right, centerY - height / 2 + height);
            var filledWidth = (int)(track.Width * Math.Clamp(load, 0, 100) / 100);
            FillRounded(graphics, palette.Line, track, height / 2);
            FillRounded(
                graphics,
                load < HIGH_LOAD ? palette.Text : palette.Warning,
                new Rectangle(track.X, track.Y, Math.Max(height, filledWidth), height),
                height / 2
            );
        }

        internal static void FillRounded(Graphics graphics, Color color, Rectangle bounds, int radius)
        {
            var smoothingMode = graphics.SmoothingMode;
            graphics.SmoothingMode = SmoothingMode.AntiAlias;
            using var brush = new SolidBrush(color);
            graphics.FillRoundedRectangle(brush, bounds, new Size(2 * radius, 2 * radius));
            graphics.SmoothingMode = smoothingMode;
        }

        private void DrawText(Graphics graphics, string text, Color color, Rectangle bounds, TextFormatFlags alignment)
        {
            TextRenderer.DrawText(graphics, text, Font, bounds, color, TEXT_FLAGS | TextFormatFlags.VerticalCenter | alignment);
        }

        private static int MeasureWidth(Graphics graphics, string text, Font font)
        {
            return TextRenderer.MeasureText(graphics, text, font, new Size(int.MaxValue, int.MaxValue), TEXT_FLAGS).Width;
        }

        private static int GetAscent(Font font)
        {
            var family = font.FontFamily;
            return font.Height * family.GetCellAscent(font.Style) / family.GetLineSpacing(font.Style);
        }

        private int ScaleToDPI(int value)
        {
            return Owner?.LogicalToDeviceUnits(value) ?? value;
        }
    }
}
