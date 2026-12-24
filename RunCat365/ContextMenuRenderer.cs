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

namespace RunCat365
{
    internal partial class ContextMenuRenderer : ToolStripProfessionalRenderer
    {
        private const int WINDOW_CORNER_PREFERENCE = 33;
        private const int ROUNDED_CORNERS = 2;
        private const int HOVER_INSET = 4;
        private const int HOVER_RADIUS = 4;
        private const string CHECK_MARK = "\u2713";

        internal static void RoundCorners(ToolStripDropDown dropDown)
        {
            var preference = ROUNDED_CORNERS;
            _ = DwmSetWindowAttribute(dropDown.Handle, WINDOW_CORNER_PREFERENCE, ref preference, sizeof(int));
        }

        protected override void OnRenderToolStripBackground(ToolStripRenderEventArgs e)
        {
            e.Graphics.Clear(MenuPalette.Current.Background);
        }

        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e)
        {
        }

        protected override void OnRenderImageMargin(ToolStripRenderEventArgs e)
        {
        }

        protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e)
        {
            if (!e.Item.Selected || !e.Item.Enabled) return;
            var inset = e.ToolStrip!.LogicalToDeviceUnits(HOVER_INSET);
            var bounds = new Rectangle(inset, 0, e.Item.Width - 2 * inset, e.Item.Height);
            SystemInfoMenuItem.FillRounded(e.Graphics, MenuPalette.Current.Hover, bounds, e.ToolStrip.LogicalToDeviceUnits(HOVER_RADIUS));
        }

        protected override void OnRenderItemText(ToolStripItemTextRenderEventArgs e)
        {
            var palette = MenuPalette.Current;
            var isHighlighted = SystemInformation.HighContrast && e.Item.Selected;
            e.TextColor = isHighlighted ? SystemColors.HighlightText : e.Item.Enabled ? palette.Text : palette.MutedText;
            var left = e.ToolStrip is ToolStripDropDownMenu { ShowImageMargin: false }
                ? e.ToolStrip.LogicalToDeviceUnits(SystemInfoMenuItem.HORIZONTAL_PADDING)
                : e.TextRectangle.Left;
            e.TextRectangle = new Rectangle(left, 0, e.Item.Width - left, e.Item.Height);
            e.TextFormat |= TextFormatFlags.VerticalCenter | TextFormatFlags.NoPadding;
            base.OnRenderItemText(e);
        }

        protected override void OnRenderArrow(ToolStripArrowRenderEventArgs e)
        {
            var arrowBounds = e.ArrowRectangle;
            arrowBounds.X -= e.Item!.Owner!.LogicalToDeviceUnits(HOVER_INSET);
            e.ArrowRectangle = arrowBounds;
            e.ArrowColor = MenuPalette.Current.MutedText;
            base.OnRenderArrow(e);
        }

        protected override void OnRenderItemCheck(ToolStripItemImageRenderEventArgs e)
        {
            if (e.Item.Image is not null) return;
            TextRenderer.DrawText(
                e.Graphics,
                CHECK_MARK,
                e.Item.Font,
                new Rectangle(e.ImageRectangle.X, 0, e.ImageRectangle.Width, e.Item.Height),
                MenuPalette.Current.Text,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPadding
            );
        }

        protected override void OnRenderItemImage(ToolStripItemImageRenderEventArgs e)
        {
            if (e.Image is null) return;
            var size = e.ImageRectangle.Size;
            var bounds = new Rectangle(new Point(e.ImageRectangle.X, (e.Item.Height - size.Height) / 2), size);
            if (e.Item is ToolStripMenuItem { Checked: true })
            {
                var highlight = Rectangle.Inflate(bounds, HOVER_INSET, HOVER_INSET);
                SystemInfoMenuItem.FillRounded(e.Graphics, MenuPalette.Current.Line, highlight, HOVER_RADIUS);
            }
            e.Graphics.DrawImage(e.Image, bounds);
        }

        protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e)
        {
            var inset = e.ToolStrip!.LogicalToDeviceUnits(SystemInfoMenuItem.HORIZONTAL_PADDING);
            using var pen = new Pen(MenuPalette.Current.Line);
            e.Graphics.DrawLine(pen, inset, e.Item.Height / 2, e.Item.Width - inset, e.Item.Height / 2);
        }

        [LibraryImport("dwmapi.dll")]
        private static partial int DwmSetWindowAttribute(nint window, int attribute, ref int value, int size);
    }
}
