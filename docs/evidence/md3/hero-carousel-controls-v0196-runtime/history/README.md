# Earlier Carousel verification

The first native replay tried to Tab directly to the hidden Actions section.
The current replay uses semantic activation for the section and the native
Tab and Enter inputs for the Carousel launcher and its actions.

The first Chrome pilot read focus before the frame updated. The current
test waits for the frame and checks both Surface focus and projected focus.

The next full Chrome run caught a clipped second row of layout choices at
320 by 580 dp with dark RTL and 200% text. The failing frame and layout put
the row's lower edge at 588 dp. The wrapper added an extra 8 dp gap beside
the existing 6 dp action-row padding. Removing the extra gap leaves the
48 dp targets and focus padding in place. The focused replay now checks both
the existing Carousel journey and the two new Hero control cases.
