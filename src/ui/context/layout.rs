use super::*;

impl UiContext {
    fn measure_leaf_content(
        node: &LayoutNode,
        extra: Option<&ExtraStyle>,
        default_font_size: f32,
        max_width: Option<f32>,
        measurer: &mut Option<&mut dyn TextMeasure>,
    ) -> [f32; 2] {
        let font_sz = node.style.font_size.unwrap_or(default_font_size);
        let weight = node.style.font_weight.unwrap_or(400);
        let wrap = node.style.wrap;
        let ellipsis = node.style.ellipsis;
        let tracking = extra.map_or(0.0, |e| e.tracking);
        let font_family = extra.and_then(|e| e.font_family.as_deref());

        let min_input = if node.role == Role::TextInput {
            if wrap {
                [160.0_f32, 80.0_f32]
            } else {
                [120.0_f32, font_sz * 1.35]
            }
        } else {
            [0.0, 0.0]
        };

        match &node.payload {
            NodePayload::Sparkline(_) => [180.0, 40.0],
            NodePayload::Segments { .. } => [16.0, 16.0],
            NodePayload::Image(_) => {
                if let Some([tw, th]) = extra.and_then(|e| e.image_size) {
                    [(tw as f32).max(1.0), (th as f32).max(1.0)]
                } else {
                    [48.0, 48.0]
                }
            }
            NodePayload::Viewport(_) => [320.0, 200.0],
            NodePayload::Rich { spans, .. } => {
                if let Some(m) = measurer.as_deref_mut() {
                    return m.measure_rich_formatted(
                        spans,
                        font_sz,
                        font_family,
                        tracking,
                        node.style.line_height,
                        max_width,
                        wrap,
                        ellipsis,
                    );
                }
                let total_chars: usize = spans.iter().map(|s| s.text.chars().count()).sum();
                let raw_w = total_chars as f32 * font_sz * (0.6 + tracking.max(-0.2));
                let lh = font_sz * node.style.line_height.max(0.5);
                if wrap {
                    if let Some(mw) = max_width {
                        if mw > 0.0 && raw_w > mw {
                            let lines = (raw_w / mw).ceil().max(1.0);
                            return [mw, lines * lh];
                        }
                    }
                }
                [raw_w, lh]
            }
            NodePayload::Text(txt) => {
                let [mw, mh] = if let Some(m) = measurer.as_deref_mut() {
                    m.measure_plain_formatted(
                        txt,
                        font_sz,
                        weight,
                        node.style.mono,
                        font_family,
                        tracking,
                        node.style.line_height,
                        max_width,
                        wrap,
                        ellipsis,
                    )
                } else {
                    let chars = txt.chars().count() as f32;
                    let raw_w = chars * font_sz * (0.6 + tracking.max(-0.2));
                    let lh = font_sz * node.style.line_height.max(0.5);
                    if wrap {
                        if let Some(mw) = max_width {
                            if mw > 0.0 && raw_w > mw {
                                let lines = (raw_w / mw).ceil().max(1.0);
                                [mw, lines * lh]
                            } else {
                                [raw_w, lh]
                            }
                        } else {
                            [raw_w, lh]
                        }
                    } else {
                        [raw_w, lh]
                    }
                };
                [mw.max(min_input[0]), mh.max(min_input[1])]
            }
            NodePayload::None => min_input,
        }
    }

    pub(super) fn measure_node(
        &mut self,
        idx: usize,
        default_font_size: f32,
        avail_w: Option<f32>,
        measurer: &mut Option<&mut dyn TextMeasure>,
    ) {
        let kind = self.nodes[idx].kind;
        let pad_x = self.nodes[idx].style.pad_l + self.nodes[idx].style.pad_r;
        let pad_y = self.nodes[idx].style.pad_t + self.nodes[idx].style.pad_b;
        let gap = self.nodes[idx].style.gap;
        let width_frac = self.extra(idx).and_then(|e| e.width_frac);
        let height_frac = self.extra(idx).and_then(|e| e.height_frac);
        let grid_min_col_w = self.extra(idx).and_then(|e| e.grid_min_col_w);
        let grid_cols = self.extra(idx).and_then(|e| e.grid_cols);
        let aspect_ratio = self.extra(idx).and_then(|e| e.aspect_ratio);
        let explicit_w = self.nodes[idx]
            .style
            .width
            .or_else(|| width_frac.and_then(|f| avail_w.map(|aw| (aw * f).max(0.0))));
        let explicit_h = self.nodes[idx]
            .style
            .height
            .or_else(|| height_frac.map(|f| (self.viewport_h * f).max(0.0)));
        let inner_avail_w = match (explicit_w.or(avail_w), self.nodes[idx].style.max_w) {
            (Some(w), Some(mw)) => Some((w.min(mw) - pad_x).max(1.0)),
            (Some(w), None) => Some((w - pad_x).max(1.0)),
            (None, Some(mw)) => Some((mw - pad_x).max(1.0)),
            (None, None) => None,
        };

        let first_child = self.nodes[idx].first_child;
        let child_count = self.nodes[idx].child_count as usize;
        match kind {
            AxisKind::Leaf => {}
            AxisKind::Col | AxisKind::ZStack => {
                let mut cid_u32 = first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.nodes[cid].next_sibling;
                    let child_avail = self.nodes[cid].style.width.or(inner_avail_w);
                    self.measure_node(cid, default_font_size, child_avail, measurer);
                    cid_u32 = next;
                }
            }
            AxisKind::Grid => {
                let grid_avail = inner_avail_w.unwrap_or(self.viewport_w);
                let cols = if let Some(min_w) = grid_min_col_w {
                    ((grid_avail + gap) / (min_w + gap)).floor().max(1.0) as usize
                } else {
                    grid_cols.unwrap_or(1).max(1)
                };
                let col_w =
                    ((grid_avail - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(1.0);
                let mut cid_u32 = first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.nodes[cid].next_sibling;
                    let child_avail = self.nodes[cid].style.width.or(Some(col_w));
                    self.measure_node(cid, default_font_size, child_avail, measurer);
                    cid_u32 = next;
                }
            }
            AxisKind::Row => {
                let mut has_grow = false;
                let mut has_wrapped_auto = false;
                let mut cid_u32 = first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.nodes[cid].next_sibling;
                    let st = self.nodes[cid].style;
                    if st.grow > 0.0 {
                        has_grow = true;
                    } else if st.wrap && st.width.is_none() && inner_avail_w.is_some() {
                        has_wrapped_auto = true;
                    } else {
                        let child_avail = st.width;
                        self.measure_node(cid, default_font_size, child_avail, measurer);
                    }
                    cid_u32 = next;
                }
                let total_gap = if child_count > 1 {
                    gap * (child_count - 1) as f32
                } else {
                    0.0
                };
                if has_wrapped_auto {
                    let mut fixed_non_wrap = 0.0_f32;
                    let mut wrap_count = 0usize;
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let c = &self.nodes[cid_u32 as usize];
                        if c.style.grow <= 0.0 {
                            if c.style.wrap && c.style.width.is_none() {
                                wrap_count += 1;
                                fixed_non_wrap += c.style.margin_l + c.style.margin_r;
                            } else {
                                fixed_non_wrap +=
                                    c.intrinsic_w + c.style.margin_l + c.style.margin_r;
                            }
                        } else {
                            fixed_non_wrap +=
                                c.style.width.unwrap_or(0.0) + c.style.margin_l + c.style.margin_r;
                        }
                        cid_u32 = c.next_sibling;
                    }
                    let rem_w = inner_avail_w.map(|iw| {
                        (iw - total_gap - fixed_non_wrap).max(1.0) / (wrap_count.max(1) as f32)
                    });
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let cid = cid_u32 as usize;
                        let next = self.nodes[cid].next_sibling;
                        let st = self.nodes[cid].style;
                        if st.grow <= 0.0 && st.wrap && st.width.is_none() {
                            self.measure_node(cid, default_font_size, rem_w, measurer);
                        }
                        cid_u32 = next;
                    }
                }
                if has_grow {
                    let mut fixed_sum = 0.0_f32;
                    let mut total_grow = 0.0_f32;
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let c = &self.nodes[cid_u32 as usize];
                        if c.style.grow > 0.0 {
                            total_grow += c.style.grow;
                            fixed_sum +=
                                c.style.width.unwrap_or(0.0) + c.style.margin_l + c.style.margin_r;
                        } else {
                            fixed_sum += c.intrinsic_w + c.style.margin_l + c.style.margin_r;
                        }
                        cid_u32 = c.next_sibling;
                    }
                    let remaining = inner_avail_w.map(|iw| (iw - total_gap - fixed_sum).max(0.0));
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let cid = cid_u32 as usize;
                        let next = self.nodes[cid].next_sibling;
                        let grow = self.nodes[cid].style.grow;
                        if grow > 0.0 {
                            let exp_w = self.nodes[cid].style.width;
                            let child_avail = match (exp_w, remaining) {
                                (Some(w), None) => Some(w),
                                (w_opt, Some(rem)) if total_grow > 0.0 => {
                                    Some(w_opt.unwrap_or(0.0) + rem * (grow / total_grow))
                                }
                                (w_opt, _) => w_opt,
                            };
                            self.measure_node(cid, default_font_size, child_avail, measurer);
                        }
                        cid_u32 = next;
                    }
                }
            }
        }

        let (content_w, mut content_h) = match kind {
            AxisKind::Leaf => {
                let ex_idx = self.nodes[idx].extra;
                let ex = if ex_idx == NONE_NODE {
                    None
                } else {
                    self.extra_styles.get(ex_idx as usize)
                };
                let [w, h] = Self::measure_leaf_content(
                    &self.nodes[idx],
                    ex,
                    default_font_size,
                    inner_avail_w,
                    measurer,
                );
                self.nodes[idx].content_w = w;
                self.nodes[idx].content_h = h;
                (w, h)
            }
            AxisKind::Row => {
                if self.nodes[idx].style.flex_wrap {
                    let max_line_w = inner_avail_w.unwrap_or(f32::INFINITY);
                    let mut line_w = 0.0_f32;
                    let mut line_h = 0.0_f32;
                    let mut max_w = 0.0_f32;
                    let mut total_h = 0.0_f32;
                    let mut on_line = 0usize;
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let c = &self.nodes[cid_u32 as usize];
                        let cw = c.intrinsic_w + c.style.margin_l + c.style.margin_r;
                        let ch = c.intrinsic_h + c.style.margin_t + c.style.margin_b;
                        let needed = if on_line > 0 { gap + cw } else { cw };
                        if on_line > 0 && line_w + needed > max_line_w {
                            max_w = max_w.max(line_w);
                            total_h += if total_h > 0.0 { gap + line_h } else { line_h };
                            line_w = cw;
                            line_h = ch;
                            on_line = 1;
                        } else {
                            line_w += needed;
                            line_h = line_h.max(ch);
                            on_line += 1;
                        }
                        cid_u32 = c.next_sibling;
                    }
                    if on_line > 0 {
                        max_w = max_w.max(line_w);
                        total_h += if total_h > 0.0 { gap + line_h } else { line_h };
                    }
                    (max_w, total_h)
                } else {
                    let mut sum_w = 0.0_f32;
                    let mut max_h = 0.0_f32;
                    let mut cid_u32 = first_child;
                    let mut i = 0usize;
                    while cid_u32 != NONE_NODE {
                        if i > 0 {
                            sum_w += gap;
                        }
                        let c = &self.nodes[cid_u32 as usize];
                        sum_w += c.intrinsic_w + c.style.margin_l + c.style.margin_r;
                        max_h = max_h.max(c.intrinsic_h + c.style.margin_t + c.style.margin_b);
                        cid_u32 = c.next_sibling;
                        i += 1;
                    }
                    (sum_w, max_h)
                }
            }
            AxisKind::Col => {
                let mut max_w = 0.0_f32;
                let mut sum_h = 0.0_f32;
                let mut cid_u32 = first_child;
                let mut i = 0usize;
                while cid_u32 != NONE_NODE {
                    if i > 0 {
                        sum_h += gap;
                    }
                    let c = &self.nodes[cid_u32 as usize];
                    max_w = max_w.max(c.intrinsic_w + c.style.margin_l + c.style.margin_r);
                    sum_h += c.intrinsic_h + c.style.margin_t + c.style.margin_b;
                    cid_u32 = c.next_sibling;
                    i += 1;
                }
                (max_w, sum_h)
            }
            AxisKind::Grid => {
                let grid_avail = inner_avail_w.unwrap_or(self.viewport_w);
                let cols = if let Some(min_w) = grid_min_col_w {
                    ((grid_avail + gap) / (min_w + gap)).floor().max(1.0) as usize
                } else {
                    grid_cols.unwrap_or(1).max(1)
                };
                let col_w =
                    ((grid_avail - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(1.0);
                let mut sum_h = 0.0_f32;
                let mut row_h = 0.0_f32;
                let mut col_i = 0usize;
                let mut row_i = 0usize;
                let mut cid_u32 = first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let c = &self.nodes[cid];
                    let c_aspect = self.extra(cid).and_then(|e| e.aspect_ratio);
                    let ch = if let (Some(r), None) = (c_aspect, c.style.height) {
                        if r > 0.0 {
                            col_w / r
                        } else {
                            c.intrinsic_h
                        }
                    } else {
                        c.intrinsic_h
                    };
                    row_h = row_h.max(ch);
                    col_i += 1;
                    let next = c.next_sibling;
                    if col_i == cols || next == NONE_NODE {
                        if row_i > 0 {
                            sum_h += gap;
                        }
                        sum_h += row_h;
                        row_h = 0.0;
                        col_i = 0;
                        row_i += 1;
                    }
                    cid_u32 = next;
                }
                let total_w = (cols as f32) * col_w + gap * (cols.saturating_sub(1)) as f32;
                (total_w, sum_h)
            }
            AxisKind::ZStack => {
                let mut max_w = 0.0_f32;
                let mut max_h = 0.0_f32;
                let mut cid_u32 = first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let [ox, oy] = self
                        .extra(cid)
                        .and_then(|e| e.offset)
                        .map_or([0.0, 0.0], |[x, y]| [x.max(0.0), y.max(0.0)]);
                    max_w = max_w.max(ox + self.nodes[cid].intrinsic_w);
                    max_h = max_h.max(oy + self.nodes[cid].intrinsic_h);
                    cid_u32 = self.nodes[cid].next_sibling;
                }
                (max_w, max_h)
            }
        };

        let mut content_w = content_w;
        if self.nodes[idx].is_scroll {
            if self.nodes[idx].role == Role::Modal {
                let top_inset = if self.has_csd_titlebar {
                    self.csd_titlebar_height.max(40.0)
                } else {
                    0.0
                };
                let max_modal_h = (self.viewport_h - top_inset - 32.0 - pad_y).max(80.0);
                content_h = content_h.min(max_modal_h);
            } else if self.nodes[idx].kind == AxisKind::Row {
                if explicit_w.is_none() && self.nodes[idx].style.max_w.is_none() {
                    if self.nodes[idx].style.grow > 0.0 {
                        content_w = 0.0;
                    } else if let Some(aw) = inner_avail_w {
                        content_w = content_w.min(aw);
                    } else {
                        content_w = content_w.min(self.viewport_w.max(180.0));
                    }
                }
            } else if explicit_h.is_none()
                && self.nodes[idx].style.max_h.is_none()
                && self.nodes[idx].style.grow <= 0.0
            {
                content_h = content_h.min(self.viewport_h.max(180.0));
            }
        }

        let mut iw = explicit_w.unwrap_or(content_w + pad_x).max(0.0);
        let mut ih = explicit_h.unwrap_or(content_h + pad_y).max(0.0);
        if let Some(ratio) = aspect_ratio {
            if ratio > 0.0 {
                if explicit_h.is_none() && (explicit_w.is_some() || avail_w.is_some()) {
                    let target_w = explicit_w.or(avail_w).unwrap_or(iw);
                    iw = target_w;
                    ih = target_w / ratio;
                } else if explicit_w.is_none() && explicit_h.is_some() {
                    iw = ih * ratio;
                }
            }
        }
        if let Some(min_w) = self.nodes[idx].style.min_w {
            iw = iw.max(min_w);
        }
        if let Some(max_w) = self.nodes[idx].style.max_w {
            iw = iw.min(max_w);
        }
        if let Some(min_h) = self.nodes[idx].style.min_h {
            ih = ih.max(min_h);
        }
        if let Some(max_h) = self.nodes[idx].style.max_h {
            ih = ih.min(max_h);
        }
        self.nodes[idx].intrinsic_w = iw;
        self.nodes[idx].intrinsic_h = ih;
    }

    pub(super) fn layout_node(
        &mut self,
        idx: usize,
        mut rect: Rect,
        scale_factor: f32,
        measurer: &mut Option<&mut dyn TextMeasure>,
    ) {
        {
            let ex = self.extra(idx);
            let s = &self.nodes[idx].style;
            if let Some(ratio) = ex.and_then(|e| e.aspect_ratio) {
                if ratio > 0.0 {
                    if s.height.is_none()
                        && ex.and_then(|e| e.height_frac).is_none()
                        && rect.w > 0.0
                    {
                        rect.h = rect.w / ratio;
                    } else if s.width.is_none()
                        && ex.and_then(|e| e.width_frac).is_none()
                        && rect.h > 0.0
                    {
                        rect.w = rect.h * ratio;
                    }
                }
            }
            if let Some(min_w) = s.min_w {
                rect.w = rect.w.max(min_w);
            }
            if let Some(max_w) = s.max_w {
                rect.w = rect.w.min(max_w);
            }
            if let Some(min_h) = s.min_h {
                rect.h = rect.h.max(min_h);
            }
            if let Some(max_h) = s.max_h {
                rect.h = rect.h.min(max_h);
            }
        }
        self.nodes[idx].rect = rect.snap(scale_factor);
        let kind = self.nodes[idx].kind;
        let is_scroll = self.nodes[idx].is_scroll;
        let scroll_id = self.nodes[idx].id;
        let first_child = self.nodes[idx].first_child;
        let child_count = self.nodes[idx].child_count as usize;
        if first_child == NONE_NODE {
            return;
        }

        let (pad_l, pad_r, pad_t, pad_b, gap, justify, align) = {
            let s = &self.nodes[idx].style;
            (
                s.pad_l, s.pad_r, s.pad_t, s.pad_b, s.gap, s.justify, s.align,
            )
        };
        let row_align = align.unwrap_or(Align::Center);
        let col_align = align.unwrap_or(Align::Start);
        let justify_center = justify == Justify::Center;
        let align_center = col_align == Align::Center;
        let distribute_main = |j: Justify, free: f32, count: usize, base_gap: f32| -> (f32, f32) {
            match j {
                Justify::Start => (0.0, base_gap),
                Justify::Center => (free * 0.5, base_gap),
                Justify::End => (free, base_gap),
                Justify::SpaceBetween => {
                    if count > 1 {
                        (0.0, base_gap + free / (count - 1) as f32)
                    } else {
                        (0.0, base_gap)
                    }
                }
                Justify::SpaceAround => {
                    if count > 0 {
                        let extra = free / count as f32;
                        (extra * 0.5, base_gap + extra)
                    } else {
                        (0.0, base_gap)
                    }
                }
            }
        };
        let inner_x = rect.x + pad_l;
        let inner_y = rect.y + pad_t;
        let inner_w = (rect.w - pad_l - pad_r).max(0.0);
        let inner_h = (rect.h - pad_t - pad_b).max(0.0);
        let total_gap = if child_count > 1 {
            gap * (child_count - 1) as f32
        } else {
            0.0
        };

        match kind {
            AxisKind::Leaf => {}
            AxisKind::Row => {
                if self.nodes[idx].style.flex_wrap {
                    let mut cursor_x = inner_x;
                    let mut cursor_y = inner_y;
                    let mut line_h = 0.0_f32;
                    let mut on_line = 0usize;
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let cid = cid_u32 as usize;
                        let next = self.nodes[cid].next_sibling;
                        let offset = self.extra(cid).and_then(|e| e.offset);
                        let (exp_w, exp_h, int_w, int_h, ml, mr, mt, mb) = {
                            let c = &self.nodes[cid];
                            (
                                c.style.width,
                                c.style.height,
                                c.intrinsic_w,
                                c.intrinsic_h,
                                c.style.margin_l,
                                c.style.margin_r,
                                c.style.margin_t,
                                c.style.margin_b,
                            )
                        };
                        let cw = exp_w.unwrap_or(int_w).max(0.0);
                        let ch = exp_h.unwrap_or(int_h).max(0.0);
                        let outer_w = cw + ml + mr;
                        let outer_h = ch + mt + mb;
                        if on_line > 0 && cursor_x + outer_w > inner_x + inner_w + 0.5 {
                            cursor_x = inner_x;
                            cursor_y += line_h + gap;
                            line_h = 0.0;
                            on_line = 0;
                        }
                        let [ox, oy] = offset.unwrap_or([0.0, 0.0]);
                        let child_rect = Rect::new(cursor_x + ml + ox, cursor_y + mt + oy, cw, ch);
                        self.layout_node(cid, child_rect, scale_factor, measurer);
                        cursor_x += outer_w + gap;
                        line_h = line_h.max(outer_h);
                        on_line += 1;
                        cid_u32 = next;
                    }
                } else {
                    let mut fixed_sum = 0.0_f32;
                    let mut total_grow = 0.0_f32;
                    let mut total_shrink_weighted = 0.0_f32;
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let c = &self.nodes[cid_u32 as usize];
                        let mx = c.style.margin_l + c.style.margin_r;
                        if !is_scroll && c.style.grow > 0.0 {
                            total_grow += c.style.grow;
                            fixed_sum += c.style.width.unwrap_or(0.0) + mx;
                        } else {
                            fixed_sum += c.intrinsic_w + mx;
                            if !is_scroll && c.style.shrink > 0.0 {
                                total_shrink_weighted += c.style.shrink * c.intrinsic_w.max(1.0);
                            }
                        }
                        cid_u32 = c.next_sibling;
                    }
                    let overflow_x = if is_scroll {
                        0.0
                    } else {
                        (fixed_sum + total_gap - inner_w).max(0.0)
                    };
                    let clamped_offset_x = if is_scroll {
                        let total_w = fixed_sum + total_gap;
                        let max_x = (total_w - inner_w).max(0.0);
                        let sc = self.scroll_states.entry(scroll_id).or_default();
                        sc.max_x = max_x;
                        sc.total_w = total_w;
                        sc.inner_w = inner_w;
                        sc.target_x = sc.target_x.clamp(0.0, max_x);
                        sc.spring_x.target = sc.target_x;
                        sc.spring_x.value = sc.spring_x.value.clamp(0.0, max_x);
                        sc.spring_x.value
                    } else {
                        0.0
                    };
                    let remaining = if is_scroll {
                        0.0
                    } else {
                        (inner_w - total_gap - fixed_sum).max(0.0)
                    };
                    let (main_off, step_gap) = if !is_scroll && total_grow <= 0.0 {
                        distribute_main(justify, remaining, child_count, gap)
                    } else {
                        (0.0, gap)
                    };
                    let mut cursor_x = if is_scroll {
                        inner_x - clamped_offset_x
                    } else {
                        inner_x + main_off
                    };
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let cid = cid_u32 as usize;
                        let next = self.nodes[cid].next_sibling;
                        let (w_frac, h_frac, offset) =
                            self.extra(cid).map_or((None, None, None), |e| {
                                (e.width_frac, e.height_frac, e.offset)
                            });
                        let (
                            grow,
                            shrink,
                            min_w,
                            exp_w,
                            exp_h,
                            int_w,
                            int_h,
                            is_container,
                            is_divider,
                            ml,
                            mr,
                            mt,
                            mb,
                            align_self,
                        ) = {
                            let c = &self.nodes[cid];
                            (
                                c.style.grow,
                                c.style.shrink,
                                c.style.min_w.unwrap_or(0.0),
                                c.style
                                    .width
                                    .or_else(|| w_frac.map(|f| (inner_w * f).max(0.0))),
                                c.style
                                    .height
                                    .or_else(|| h_frac.map(|f| (inner_h * f).max(0.0))),
                                c.intrinsic_w,
                                c.intrinsic_h,
                                c.kind != AxisKind::Leaf,
                                c.role == Role::SplitDivider
                                    || c.role == Role::Divider
                                    || c.role == Role::Viewport,
                                c.style.margin_l,
                                c.style.margin_r,
                                c.style.margin_t,
                                c.style.margin_b,
                                c.style.align_self,
                            )
                        };
                        let cw = if grow > 0.0 && total_grow > 0.0 {
                            exp_w.unwrap_or(0.0) + remaining * (grow / total_grow)
                        } else if !is_scroll
                            && overflow_x > 0.0
                            && shrink > 0.0
                            && total_shrink_weighted > 0.0
                        {
                            let cut =
                                overflow_x * ((shrink * int_w.max(1.0)) / total_shrink_weighted);
                            (int_w - cut).max(min_w)
                        } else {
                            int_w
                        };
                        let eff_align = align_self.unwrap_or(row_align);
                        let avail_cross_h = (inner_h - mt - mb).max(0.0);
                        let ch = if let Some(h) = exp_h {
                            h
                        } else if eff_align == Align::Stretch
                            // Containers fill the cross axis unless `align_self` opts out.
                            || (align_self.is_none() && (is_container || is_divider))
                        {
                            avail_cross_h
                        } else {
                            int_h.min(avail_cross_h)
                        };
                        let [ox, oy] = offset.unwrap_or([0.0, 0.0]);
                        let cy = match eff_align {
                            Align::Start | Align::Stretch => inner_y + mt + oy,
                            Align::Center => {
                                inner_y + mt + ((avail_cross_h - ch).max(0.0) * 0.5) + oy
                            }
                            Align::End => inner_y + mt + (avail_cross_h - ch).max(0.0) + oy,
                        };
                        let child_rect =
                            Rect::new(cursor_x + ml + ox, cy, cw.max(0.0), ch.max(0.0));
                        self.layout_node(cid, child_rect, scale_factor, measurer);
                        cursor_x += ml + cw.max(0.0) + mr + step_gap;
                        cid_u32 = next;
                    }
                }
            }
            AxisKind::Col => {
                let mut fixed_sum = 0.0_f32;
                let mut total_grow = 0.0_f32;
                let mut total_shrink_weighted = 0.0_f32;
                if !is_scroll {
                    let mut cid_u32 = first_child;
                    while cid_u32 != NONE_NODE {
                        let c = &self.nodes[cid_u32 as usize];
                        let my = c.style.margin_t + c.style.margin_b;
                        if c.style.grow > 0.0 {
                            total_grow += c.style.grow;
                            fixed_sum += c.style.height.unwrap_or(0.0) + my;
                        } else {
                            fixed_sum += c.intrinsic_h + my;
                            if c.style.shrink > 0.0 {
                                total_shrink_weighted += c.style.shrink * c.intrinsic_h.max(1.0);
                            }
                        }
                        cid_u32 = c.next_sibling;
                    }
                }
                let overflow_y = if is_scroll {
                    0.0
                } else {
                    (fixed_sum + total_gap - inner_h).max(0.0)
                };
                let remaining = (inner_h - total_gap - fixed_sum).max(0.0);
                let (mut content_y, step_gap) = if !is_scroll && total_grow <= 0.0 {
                    distribute_main(justify, remaining, child_count, gap)
                } else {
                    (0.0_f32, gap)
                };
                let scroll_axis_x = self.nodes[idx].scroll_axis_x;
                let (clamped_offset, clamped_offset_x) = if is_scroll {
                    let mut total_h = 0.0_f32;
                    let mut total_w = 0.0_f32;
                    let mut cid_u32 = first_child;
                    let mut i = 0usize;
                    while cid_u32 != NONE_NODE {
                        if i > 0 {
                            total_h += gap;
                        }
                        let c = &self.nodes[cid_u32 as usize];
                        total_h += c.intrinsic_h + c.style.margin_t + c.style.margin_b;
                        total_w = total_w.max(c.intrinsic_w + c.style.margin_l + c.style.margin_r);
                        cid_u32 = c.next_sibling;
                        i += 1;
                    }
                    let max_y = (total_h - inner_h).max(0.0);
                    let max_x = if scroll_axis_x {
                        (total_w - inner_w).max(0.0)
                    } else {
                        0.0
                    };
                    let snap_bottom = self.pending_scroll_to_bottom.remove(&scroll_id);
                    let sc = self.scroll_states.entry(scroll_id).or_default();
                    sc.max_y = max_y;
                    sc.total_h = total_h;
                    sc.inner_h = inner_h;
                    if scroll_axis_x {
                        sc.max_x = max_x;
                        sc.total_w = total_w;
                        sc.inner_w = inner_w;
                        sc.target_x = sc.target_x.clamp(0.0, max_x);
                        sc.spring_x.target = sc.target_x;
                        sc.spring_x.value = sc.spring_x.value.clamp(0.0, max_x);
                    }
                    let off_y = if snap_bottom {
                        sc.target_y = max_y;
                        sc.spring.target = max_y;
                        sc.spring.value = max_y;
                        sc.spring.velocity = 0.0;
                        max_y
                    } else {
                        sc.target_y = sc.target_y.clamp(0.0, max_y);
                        sc.spring.target = sc.target_y;
                        sc.spring.value = sc.spring.value.clamp(0.0, max_y);
                        sc.spring.value
                    };
                    let off_x = if scroll_axis_x {
                        sc.spring_x.value
                    } else {
                        0.0
                    };
                    (off_y, off_x)
                } else {
                    (0.0, 0.0)
                };

                let mut cid_u32 = first_child;
                let mut i = 0usize;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.nodes[cid].next_sibling;
                    if i > 0 {
                        content_y += step_gap;
                    }
                    let (w_frac, h_frac, explicit_pos, offset, sticky_top) =
                        self.extra(cid).map_or((None, None, None, None, None), |e| {
                            (e.width_frac, e.height_frac, e.pos, e.offset, e.sticky_top)
                        });
                    let (
                        grow,
                        shrink,
                        min_h,
                        exp_w,
                        exp_h,
                        int_w,
                        int_h,
                        is_container,
                        is_divider,
                        wrap,
                        pad_x,
                        pad_y,
                        ml,
                        mr,
                        mt,
                        mb,
                        align_self,
                    ) = {
                        let c = &self.nodes[cid];
                        (
                            c.style.grow,
                            c.style.shrink,
                            c.style.min_h.unwrap_or(0.0),
                            c.style
                                .width
                                .or_else(|| w_frac.map(|f| (inner_w * f).max(0.0))),
                            c.style
                                .height
                                .or_else(|| h_frac.map(|f| (inner_h * f).max(0.0))),
                            c.intrinsic_w,
                            c.intrinsic_h,
                            c.kind != AxisKind::Leaf,
                            c.role == Role::SplitDivider
                                || c.role == Role::Divider
                                || c.role == Role::Viewport
                                || c.role == Role::TextInput,
                            c.style.wrap,
                            c.style.pad_l + c.style.pad_r,
                            c.style.pad_t + c.style.pad_b,
                            c.style.margin_l,
                            c.style.margin_r,
                            c.style.margin_t,
                            c.style.margin_b,
                            c.style.align_self,
                        )
                    };
                    let avail_cross_w = (inner_w - ml - mr).max(0.0);
                    let eff_align = align_self.unwrap_or(col_align);
                    let ch = if !is_scroll && grow > 0.0 && total_grow > 0.0 {
                        exp_h.unwrap_or(0.0) + remaining * (grow / total_grow)
                    } else if !is_scroll
                        && overflow_y > 0.0
                        && shrink > 0.0
                        && total_shrink_weighted > 0.0
                    {
                        let cut = overflow_y * ((shrink * int_h.max(1.0)) / total_shrink_weighted);
                        (int_h - cut).max(min_h)
                    } else if let Some(h) = exp_h {
                        h
                    } else if wrap && !is_container {
                        let cw_est = exp_w.unwrap_or(avail_cross_w);
                        let max_cw = (cw_est - pad_x).max(1.0);
                        let ex_idx = self.nodes[cid].extra;
                        let ex = if ex_idx == NONE_NODE {
                            None
                        } else {
                            self.extra_styles.get(ex_idx as usize)
                        };
                        let [_, measured_h] = Self::measure_leaf_content(
                            &self.nodes[cid],
                            ex,
                            self.theme.font_size,
                            Some(max_cw),
                            measurer,
                        );
                        measured_h + pad_y
                    } else {
                        int_h
                    };
                    let cw = if let Some(w) = exp_w {
                        w
                    } else if is_scroll && scroll_axis_x {
                        int_w.max(avail_cross_w)
                    } else if eff_align == Align::Stretch
                        || wrap
                        || (align_self.is_none() && (is_container || is_divider))
                    {
                        avail_cross_w
                    } else {
                        int_w.min(avail_cross_w)
                    };
                    let (cx, cy) = if let Some([px, py]) = explicit_pos {
                        (px, py)
                    } else {
                        let [ox, oy] = offset.unwrap_or([0.0, 0.0]);
                        let base_x = match eff_align {
                            Align::Start | Align::Stretch => inner_x + ml + ox,
                            Align::Center => {
                                inner_x + ml + ((avail_cross_w - cw).max(0.0) * 0.5) + ox
                            }
                            Align::End => inner_x + ml + (avail_cross_w - cw).max(0.0) + ox,
                        };
                        let cx = base_x - clamped_offset_x;
                        let raw_y = inner_y + content_y + mt - clamped_offset + oy;
                        let final_y = if is_scroll {
                            if let Some(top_off) = sticky_top {
                                let min_y = inner_y + top_off;
                                let max_y = (inner_y + inner_h - ch).max(min_y);
                                raw_y.max(min_y).min(max_y)
                            } else {
                                raw_y
                            }
                        } else {
                            raw_y
                        };
                        (cx, final_y)
                    };
                    let child_rect = Rect::new(cx, cy, cw.max(0.0), ch.max(0.0));
                    self.layout_node(cid, child_rect, scale_factor, measurer);
                    content_y += mt + ch.max(0.0) + mb;
                    cid_u32 = next;
                    i += 1;
                }
            }
            AxisKind::Grid => {
                let grid_min_col_w = self.extra(idx).and_then(|e| e.grid_min_col_w);
                let grid_cols = self.extra(idx).and_then(|e| e.grid_cols);
                let cols = if let Some(min_w) = grid_min_col_w {
                    ((inner_w + gap) / (min_w + gap)).floor().max(1.0) as usize
                } else {
                    grid_cols.unwrap_or(1).max(1)
                };
                let col_w =
                    ((inner_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(0.0);
                let mut cursor_y = inner_y;
                let mut row_start = first_child;
                while row_start != NONE_NODE {
                    let mut row_h = 0.0_f32;
                    let mut cur = row_start;
                    let mut count_in_row = 0usize;
                    while cur != NONE_NODE && count_in_row < cols {
                        let cid = cur as usize;
                        let c = &self.nodes[cid];
                        let (h_frac, aspect) = self
                            .extra(cid)
                            .map_or((None, None), |e| (e.height_frac, e.aspect_ratio));
                        let ch = if let Some(h) = c
                            .style
                            .height
                            .or_else(|| h_frac.map(|f| (inner_h * f).max(0.0)))
                        {
                            h
                        } else if let Some(r) = aspect {
                            if r > 0.0 {
                                col_w / r
                            } else {
                                c.intrinsic_h
                            }
                        } else {
                            c.intrinsic_h
                        };
                        row_h = row_h.max(ch);
                        cur = c.next_sibling;
                        count_in_row += 1;
                    }
                    let next_row_start = cur;
                    let mut cur = row_start;
                    let mut col_idx = 0usize;
                    while cur != next_row_start && cur != NONE_NODE {
                        let cid = cur as usize;
                        let next = self.nodes[cid].next_sibling;
                        let (h_frac, c_aspect, offset) =
                            self.extra(cid).map_or((None, None, None), |e| {
                                (e.height_frac, e.aspect_ratio, e.offset)
                            });
                        let c_exp_h = self.nodes[cid]
                            .style
                            .height
                            .or_else(|| h_frac.map(|f| (inner_h * f).max(0.0)));
                        let ch = c_exp_h.unwrap_or_else(|| {
                            if let Some(r) = c_aspect {
                                if r > 0.0 {
                                    col_w / r
                                } else {
                                    row_h
                                }
                            } else {
                                row_h
                            }
                        });
                        let [ox, oy] = offset.unwrap_or([0.0, 0.0]);
                        let cx = inner_x + (col_idx as f32) * (col_w + gap) + ox;
                        let child_rect = Rect::new(cx, cursor_y + oy, col_w, ch.max(0.0));
                        self.layout_node(cid, child_rect, scale_factor, measurer);
                        cur = next;
                        col_idx += 1;
                    }
                    cursor_y += row_h + gap;
                    row_start = next_row_start;
                }
            }
            AxisKind::ZStack => {
                let mut cid_u32 = first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.nodes[cid].next_sibling;
                    let (w_frac, h_frac, explicit_pos, offset) =
                        self.extra(cid).map_or((None, None, None, None), |e| {
                            (e.width_frac, e.height_frac, e.pos, e.offset)
                        });
                    let (grow, exp_w, exp_h, int_w, int_h, is_container, is_modal) = {
                        let c = &self.nodes[cid];
                        (
                            c.style.grow,
                            c.style
                                .width
                                .or_else(|| w_frac.map(|f| (inner_w * f).max(0.0))),
                            c.style
                                .height
                                .or_else(|| h_frac.map(|f| (inner_h * f).max(0.0))),
                            c.intrinsic_w,
                            c.intrinsic_h,
                            c.kind != AxisKind::Leaf,
                            c.role == Role::Modal,
                        )
                    };
                    let has_pos = explicit_pos.is_some() || offset.is_some();
                    let cw = exp_w.unwrap_or_else(|| {
                        if grow > 0.0 || (is_container && !align_center && !is_modal && !has_pos) {
                            inner_w
                        } else {
                            int_w.min(inner_w)
                        }
                    });
                    let ch = exp_h.unwrap_or_else(|| {
                        if grow > 0.0 || (is_container && !justify_center && !is_modal && !has_pos)
                        {
                            inner_h
                        } else {
                            int_h.min(inner_h)
                        }
                    });
                    let (cx, cy) = if let Some([px, py]) = explicit_pos {
                        (px, py)
                    } else if let Some([ox, oy]) = offset {
                        (inner_x + ox, inner_y + oy)
                    } else {
                        let cx = if align_center {
                            inner_x + ((inner_w - cw).max(0.0) * 0.5)
                        } else {
                            inner_x
                        };
                        let cy = if justify_center {
                            inner_y + ((inner_h - ch).max(0.0) * 0.5)
                        } else {
                            inner_y
                        };
                        (cx, cy)
                    };
                    let child_rect = Rect::new(cx, cy, cw.max(0.0), ch.max(0.0));
                    self.layout_node(cid, child_rect, scale_factor, measurer);
                    cid_u32 = next;
                }
            }
        }
    }

    pub(super) fn flush_interacts(
        &mut self,
        parent_idx: usize,
        child_pos: usize,
        active_clip: Option<Rect>,
    ) {
        for (p, c, hit) in &self.pending_interacts {
            if *p == parent_idx && *c == child_pos {
                let mut h = hit.clone();
                if h.clip.is_none() {
                    h.clip = active_clip;
                }
                self.pending_hits.push(h);
            }
        }
    }

    pub(super) fn emit_node(
        &mut self,
        nodes: &mut [LayoutNode],
        idx: usize,
        is_overlay: bool,
        active_clip: Option<Rect>,
        in_active_modal: bool,
        measurer: &mut Option<&mut dyn TextMeasure>,
    ) {
        let node = core::mem::take(&mut nodes[idx]);
        let ex_opt = if node.extra == NONE_NODE {
            None
        } else {
            self.extra_styles.get(node.extra as usize).cloned()
        };
        let ex_ref = ex_opt.as_ref();
        self.pending_rects.insert(node.id, node.rect);
        if !node.enabled {
            self.pending_disabled_ids.insert(node.id);
        }

        if node.enabled && self.hovered_id == Some(node.id) {
            if let Some(tip) = ex_ref.and_then(|e| e.tooltip.as_ref()) {
                if self.hover_elapsed_s >= TOOLTIP_DELAY_S {
                    self.pending_tooltip = Some((node.rect, tip.clone()));
                } else {
                    self.has_active_tooltip_timer = true;
                    self.request_wake_in(f64::from(TOOLTIP_DELAY_S - self.hover_elapsed_s));
                }
            }
        }

        let focused = node.enabled && self.focused_id == Some(node.id);
        if ex_ref.is_some_and(|e| e.cursor_glow) {
            self.has_active_cursor_glow = true;
        }
        if ex_ref.is_some_and(|e| e.shimmer) {
            self.has_active_shimmer = true;
        }
        if in_active_modal && node.focusable && node.enabled {
            self.pending_modal_focus_ids.push(node.id);
        }

        self.pending_semantics.push(SemanticNode {
            id: node.id,
            role: node.role,
            label: node.label,
            value: node.semantic_value,
            bounds: node.rect,
            focused,
            enabled: node.enabled,
            focusable: node.focusable,
            is_overlay,
        });

        let vp_rect = Rect::new(0.0, 0.0, self.viewport_w, self.viewport_h);
        let visible_bounds = match active_clip {
            Some(c) => c.intersect(vp_rect),
            None => vp_rect,
        };
        let inter = node.rect.intersect(visible_bounds);
        if inter.w > 0.0 && inter.h > 0.0 {
            self.pending_in_view.insert(node.id);
        }

        let [tx_off, ty_off] = ex_ref.map_or([0.0, 0.0], |e| e.translate);
        let ex_scale = ex_ref.map_or(1.0, |e| e.scale);
        let ex_rot = ex_ref.map_or(0.0, |e| e.rotate_rad);
        let xform = [ex_scale, ex_rot, tx_off, ty_off];
        let hit_bounds = Rect::new(
            node.rect.x + tx_off,
            node.rect.y + ty_off,
            node.rect.w,
            node.rect.h,
        );
        let inv_xform = if (ex_scale - 1.0).abs() > 1e-4 || ex_rot.abs() > 1e-4 {
            Some([
                hit_bounds.x + hit_bounds.w * 0.5,
                hit_bounds.y + hit_bounds.h * 0.5,
                ex_scale,
                ex_rot,
            ])
        } else {
            None
        };

        if node.hit_testable && !node.style.passthrough {
            let default_cursor = match node.role {
                Role::Button
                | Role::Toggle
                | Role::Checkbox
                | Role::Radio
                | Role::Dropdown
                | Role::Tab
                | Role::MenuItem => Some(CursorIcon::Pointer),
                Role::TextInput => Some(CursorIcon::Text),
                Role::SplitDivider => {
                    if node.rect.w > node.rect.h {
                        Some(CursorIcon::ResizeV)
                    } else {
                        Some(CursorIcon::ResizeH)
                    }
                }
                _ => None,
            };
            let slop = ex_ref.map_or(0.0, |e| e.hit_slop).max(0.0);
            self.pending_hits.push(HitNode {
                id: node.id,
                bounds: Rect::new(
                    hit_bounds.x - slop,
                    hit_bounds.y - slop,
                    hit_bounds.w + slop * 2.0,
                    hit_bounds.h + slop * 2.0,
                ),
                clip: active_clip,
                focusable: node.focusable,
                enabled: node.enabled,
                is_overlay,
                cursor: ex_ref.and_then(|e| e.cursor).or(default_cursor),
                inv_xform,
                ripple: ex_ref.and_then(|e| e.ripple).unwrap_or(self.theme.ripple),
            });
        }

        if node.is_scroll {
            let (max_x, max_y) = self
                .scroll_states
                .get(&node.id)
                .map_or((0.0, 0.0), |s| (s.max_x, s.max_y));
            self.pending_scroll_targets.push(ScrollHitTarget {
                id: node.id,
                bounds: node.rect,
                clip: active_clip,
                is_overlay,
                axis_x: node.scroll_axis_x || node.kind == AxisKind::Row,
                axis_y: node.scroll_axis_y || node.kind == AxisKind::Col,
                max_x,
                max_y,
            });
        }

        let ripple = self
            .ripples
            .iter()
            .rfind(|r| r.id == node.id)
            .map(|r| (r.center, r.progress));
        let shimmer_phase = if ex_ref.is_some_and(|e| e.shimmer) {
            Some(self.shimmer_phase)
        } else {
            None
        };

        let hovered = node.enabled && self.hovered_id == Some(node.id);
        let pressed = node.enabled && self.pressed_id == Some(node.id);
        let transition_ms = ex_ref.map_or(0.0, |e| e.transition_ms);
        let state_t = if transition_ms > 0.0 && node.enabled {
            let target = if pressed || hovered { 1.0 } else { 0.0 };
            self.ids.push_u64(node.id.0);
            let t = self.anim("__state_color__", target, transition_ms);
            self.ids.pop_id();
            t
        } else {
            1.0
        };

        let target_cmds = if is_overlay {
            &mut self.draw_list.overlay_cmds
        } else {
            &mut self.draw_list.base_cmds
        };

        let focus_bd = ex_ref.and_then(|e| e.focus_bd);
        let hover_bd = ex_ref.and_then(|e| e.hover_bd);
        let (border_width, border_color) = if focused && focus_bd.is_some() {
            (
                node.style.border_width.max(2.0),
                focus_bd.unwrap_or(self.theme.focus_ring),
            )
        } else if hovered && hover_bd.is_some() {
            (
                node.style.border_width.max(1.0),
                hover_bd.unwrap_or(node.style.border_color),
            )
        } else {
            (node.style.border_width, node.style.border_color)
        };
        let corner_radii_opt = ex_ref.and_then(|e| e.corner_radii);
        let corner_fillet = ex_ref.map_or(0.0, |e| e.corner_fillet);
        let resolved_corners = corner_radii_opt.unwrap_or([node.style.radius; 4]);
        let draw_radius = if node.style.shape == RectShape::Bevel {
            if corner_fillet > 0.0 {
                corner_fillet
            } else if corner_radii_opt.is_some()
                && node.style.radius > 0.0
                && corner_radii_opt != Some([node.style.radius; 4])
            {
                node.style.radius
            } else {
                0.0
            }
        } else if matches!(
            node.style.shape,
            RectShape::Hexagon | RectShape::HexagonPointy
        ) && corner_fillet > 0.0
        {
            corner_fillet
        } else {
            node.style.radius
        };

        let eff_opacity = node.style.opacity.clamp(0.0, 1.0);
        let mul_alpha = |c: Color| -> Color {
            if eff_opacity >= 0.999 {
                c
            } else {
                Color::rgba(c.r, c.g, c.b, (f32::from(c.a) * eff_opacity).round() as u8)
            }
        };
        let hover_bg = ex_ref.and_then(|e| e.hover_bg);
        let active_bg = ex_ref.and_then(|e| e.active_bg);
        let disabled_bg = ex_ref.and_then(|e| e.disabled_bg);
        let hover_fg = ex_ref.and_then(|e| e.hover_fg);
        let active_fg = ex_ref.and_then(|e| e.active_fg);
        let disabled_fg = ex_ref.and_then(|e| e.disabled_fg);

        let resolved_bg = if !node.enabled {
            disabled_bg.or(node.style.bg)
        } else if transition_ms > 0.0 && (hover_bg.is_some() || active_bg.is_some()) {
            let base = node.style.bg.unwrap_or(Color::TRANSPARENT);
            let target = if pressed {
                active_bg.or(hover_bg).unwrap_or(base)
            } else {
                hover_bg.unwrap_or(base)
            };
            Some(base.lerp(target, state_t))
        } else if pressed {
            active_bg.or(hover_bg).or(node.style.bg)
        } else if hovered {
            hover_bg.or(node.style.bg)
        } else {
            node.style.bg
        }
        .map(mul_alpha);
        let resolved_fg = if !node.enabled {
            disabled_fg.or(node.style.fg)
        } else if transition_ms > 0.0 && (hover_fg.is_some() || active_fg.is_some()) {
            let base = node.style.fg.unwrap_or(self.theme.text);
            let target = if pressed {
                active_fg.or(hover_fg).unwrap_or(base)
            } else {
                hover_fg.unwrap_or(base)
            };
            Some(base.lerp(target, state_t))
        } else if pressed {
            active_fg.or(hover_fg).or(node.style.fg)
        } else if hovered {
            hover_fg.or(node.style.fg)
        } else {
            node.style.fg
        };

        let resolved_bg_grad = ex_ref.and_then(|e| e.bg_grad).map(|mut g| {
            g.c0 = mul_alpha(g.c0);
            g.c1 = mul_alpha(g.c1);
            g
        });
        let resolved_bd_grad = ex_ref.and_then(|e| e.bd_grad).map(|mut g| {
            g.c0 = mul_alpha(g.c0);
            g.c1 = mul_alpha(g.c1);
            g
        });

        let shadow_blur = ex_ref.map_or(0.0, |e| e.shadow_blur);
        let shadow_color = ex_ref.map_or(Color::TRANSPARENT, |e| e.shadow_color);
        let glass = ex_ref.is_some_and(|e| e.glass);
        let cursor_glow = ex_ref.is_some_and(|e| e.cursor_glow);
        let shimmer = ex_ref.is_some_and(|e| e.shimmer);

        let has_image = matches!(node.payload, NodePayload::Image(_));
        if !has_image
            && (resolved_bg.is_some()
                || resolved_bg_grad.is_some()
                || resolved_bd_grad.is_some()
                || border_width > 0.0
                || shadow_blur > 0.0
                || glass
                || cursor_glow
                || shimmer)
        {
            let bg_draw = resolved_bg.unwrap_or(Color::TRANSPARENT);
            target_cmds.push(DrawCmd::Rect {
                rect: node.rect,
                bg: bg_draw,
                bg_grad: resolved_bg_grad,
                border_width,
                border_color: mul_alpha(border_color),
                bd_grad: resolved_bd_grad,
                radius: draw_radius,
                corner_radii: resolved_corners,
                shadow_blur,
                shadow_color: mul_alpha(shadow_color),
                shape: node.style.shape,
                glass,
                cursor_glow,
                ripple,
                shimmer_phase,
                transform: xform,
            });
        } else if has_image
            && (resolved_bg.is_some() || resolved_bg_grad.is_some() || shadow_blur > 0.0)
        {
            target_cmds.push(DrawCmd::Rect {
                rect: node.rect,
                bg: resolved_bg.unwrap_or(Color::TRANSPARENT),
                bg_grad: resolved_bg_grad,
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                bd_grad: None,
                radius: draw_radius,
                corner_radii: resolved_corners,
                shadow_blur,
                shadow_color: mul_alpha(shadow_color),
                shape: node.style.shape,
                glass: false,
                cursor_glow: false,
                ripple: None,
                shimmer_phase: None,
                transform: xform,
            });
        }

        if let Some([bl, br, bt, bb]) = ex_ref.and_then(|e| e.border_sides) {
            let bcol = mul_alpha(ex_ref.map_or(Color::TRANSPARENT, |e| e.border_sides_color));
            let sides = [
                (bl, Rect::new(node.rect.x, node.rect.y, bl, node.rect.h)),
                (
                    br,
                    Rect::new(node.rect.x + node.rect.w - br, node.rect.y, br, node.rect.h),
                ),
                (bt, Rect::new(node.rect.x, node.rect.y, node.rect.w, bt)),
                (
                    bb,
                    Rect::new(node.rect.x, node.rect.y + node.rect.h - bb, node.rect.w, bb),
                ),
            ];
            for (sw, sr) in sides {
                if sw > 0.0 && sr.w > 0.0 && sr.h > 0.0 {
                    target_cmds.push(DrawCmd::Rect {
                        rect: sr,
                        bg: bcol,
                        bg_grad: None,
                        border_width: 0.0,
                        border_color: Color::TRANSPARENT,
                        bd_grad: None,
                        radius: 0.0,
                        corner_radii: [0.0; 4],
                        shadow_blur: 0.0,
                        shadow_color: Color::TRANSPARENT,
                        shape: RectShape::Box,
                        glass: false,
                        cursor_glow: false,
                        ripple: None,
                        shimmer_phase: None,
                        transform: [1.0, 0.0, tx_off, ty_off],
                    });
                }
            }
        }

        let focus_ring_width = ex_ref.and_then(|e| e.focus_ring_width);
        let focus_ring_color = ex_ref.and_then(|e| e.focus_ring_color);
        let focus_ring_offset = ex_ref.and_then(|e| e.focus_ring_offset);
        let show_focus_ring = focused
            && !node.style.no_focus_ring
            && !matches!(node.role, Role::Toggle | Role::Checkbox | Role::Radio)
            && focus_bd.is_none()
            && (self.focus_visible || focus_ring_width.is_some() || focus_ring_color.is_some());
        if show_focus_ring {
            let ring_w = focus_ring_width
                .unwrap_or(self.theme.focus_ring_width)
                .max(0.0);
            let ring_col = focus_ring_color.unwrap_or(self.theme.focus_ring);
            let ring_off = focus_ring_offset.unwrap_or(self.theme.focus_ring_offset);
            if ring_w > 0.0 && ring_col.a > 0 {
                let ring_rect = Rect::new(
                    node.rect.x - ring_off,
                    node.rect.y - ring_off,
                    (node.rect.w + 2.0 * ring_off).max(0.0),
                    (node.rect.h + 2.0 * ring_off).max(0.0),
                );
                let pad_r = ring_off.max(0.0);
                let ring_corners = [
                    (resolved_corners[0] + pad_r).max(0.0),
                    (resolved_corners[1] + pad_r).max(0.0),
                    (resolved_corners[2] + pad_r).max(0.0),
                    (resolved_corners[3] + pad_r).max(0.0),
                ];
                let ring_radius = (draw_radius + pad_r).max(0.0);
                target_cmds.push(DrawCmd::Rect {
                    rect: ring_rect,
                    bg: Color::TRANSPARENT,
                    bg_grad: None,
                    border_width: ring_w,
                    border_color: mul_alpha(ring_col),
                    bd_grad: None,
                    radius: ring_radius,
                    corner_radii: ring_corners,
                    shadow_blur: 0.0,
                    shadow_color: Color::TRANSPARENT,
                    shape: node.style.shape,
                    glass: false,
                    cursor_glow: false,
                    ripple: None,
                    shimmer_phase: None,
                    transform: xform,
                });
            }
        }

        let avail_w = (node.rect.w - node.style.pad_l - node.style.pad_r).max(0.0);
        let avail_h = (node.rect.h - node.style.pad_t - node.style.pad_b).max(0.0);
        // Buttons center their content by shifting the text rect, but only under the default
        // `Left` alignment; an explicit `Center`/`Right` aligns within the full content box instead
        // (shifting as well would center twice).
        let tx = if node.role == Role::Button
            && node.style.text_align == crate::ui::types::TextAlign::Left
            && node.content_w > 0.0
            && node.content_w < avail_w
        {
            node.rect.x + node.style.pad_l + (avail_w - node.content_w) * 0.5
        } else {
            node.rect.x + node.style.pad_l
        };
        let ty = if (node.role == Role::Button
            || (!node.style.wrap && matches!(node.role, Role::Label | Role::TextInput)))
            && node.content_h > 0.0
            && node.content_h < avail_h
        {
            node.rect.y + node.style.pad_t + (avail_h - node.content_h) * 0.5
        } else {
            node.rect.y + node.style.pad_t
        };
        let tw = (node.rect.x + node.rect.w - node.style.pad_r - tx).max(0.0);
        let th = (node.rect.y + node.rect.h - node.style.pad_b - ty).max(0.0);
        let text_rect = Rect::new(tx, ty, tw, th).snap(self.scale_factor);
        let font_sz = node.style.font_size.unwrap_or(self.theme.font_size);
        let font_weight = node.style.font_weight.unwrap_or(400);
        let tracking = ex_ref.map_or(0.0, |e| e.tracking);
        let font_family = ex_ref.and_then(|e| e.font_family.clone());
        let selection_bg = ex_ref.and_then(|e| e.selection_bg);
        let placeholder = ex_ref.and_then(|e| e.placeholder.clone());

        let node_text_ref = match &node.payload {
            NodePayload::Text(s) => Some(s.as_str()),
            _ => None,
        };

        let is_text_input = node.role == Role::TextInput;
        let (text_scroll_x, text_scroll_y) = match self.focused_text_scroll {
            Some((sid, sx, sy)) if sid == node.id => (sx, sy),
            _ => (0.0, 0.0),
        };

        // Build exact shaped TextLayoutSnapshot via `cosmic-text` (or fallback) for TextInput / selectable nodes.
        let text_snapshot = if is_text_input || node.style.selectable {
            let full_for_snap: Option<String> = match &node.payload {
                NodePayload::Text(t) => Some(t.clone()),
                NodePayload::Rich { spans, .. } => {
                    Some(spans.iter().map(|s| s.text.as_str()).collect::<String>())
                }
                _ => None,
            };
            full_for_snap.map(|txt| {
                let snap = if let Some(m) = measurer.as_deref_mut() {
                    m.layout_plain_snapshot(
                        &txt,
                        text_rect,
                        font_sz,
                        font_weight,
                        node.style.mono,
                        font_family.as_deref(),
                        node.style.wrap,
                        node.style.text_align,
                        tracking,
                        node.style.line_height,
                    )
                } else {
                    TextLayoutSnapshot::fallback_plain(
                        &txt,
                        text_rect,
                        font_sz,
                        node.style.line_height,
                        node.style.wrap,
                    )
                };
                self.pending_text_layouts.insert(node.id, snap.clone());
                snap
            })
        } else {
            None
        };

        let caret_rect =
            if let (Some((cid, mut byte_pos)), Some(txt)) = (self.focused_caret, node_text_ref) {
                if cid == node.id {
                    byte_pos = byte_pos.min(txt.len());
                    while byte_pos > 0 && !txt.is_char_boundary(byte_pos) {
                        byte_pos -= 1;
                    }
                    let (cx, cy, ch) = if let Some(ref snap) = text_snapshot {
                        let (_, lx, ly, lh) = snap.caret_local(byte_pos);
                        let raw_x = text_rect.x + lx - text_scroll_x;
                        let raw_y = text_rect.y + ly - text_scroll_y;
                        let clamped_x = raw_x.clamp(
                            text_rect.x,
                            (text_rect.x + text_rect.w - 2.0).max(text_rect.x),
                        );
                        let clamped_y = raw_y.clamp(
                            text_rect.y,
                            (text_rect.y + text_rect.h - font_sz).max(text_rect.y),
                        );
                        (
                            clamped_x,
                            clamped_y,
                            (lh * 0.88).min(text_rect.h.max(font_sz)),
                        )
                    } else {
                        (
                            text_rect.x,
                            text_rect.y,
                            (font_sz * 1.18).min(text_rect.h.max(font_sz)),
                        )
                    };
                    let crect = Rect::new(cx, cy, 2.0, ch).snap(self.scale_factor);
                    self.prev_caret_rects.insert(node.id, crect);
                    self.focused_caret_rect_cache = Some(crect);
                    self.focused_caret_visible.then_some(crect)
                } else {
                    None
                }
            } else {
                None
            };

        let clip_text_inner = is_text_input && text_rect.w > 0.0 && text_rect.h > 0.0;
        let target_cmds = if is_overlay {
            &mut self.draw_list.overlay_cmds
        } else {
            &mut self.draw_list.base_cmds
        };
        if clip_text_inner {
            target_cmds.push(DrawCmd::PushClip(text_rect));
        }

        if let Some((fid, s0_raw, s1_raw)) = self.focused_selection {
            if fid == node.id && s1_raw > s0_raw {
                if let Some(ref snap) = text_snapshot {
                    let pcol = self.theme.primary;
                    let sel_bg =
                        selection_bg.unwrap_or_else(|| Color::rgba(pcol.r, pcol.g, pcol.b, 85));
                    for r in snap.selection_rects_local(s0_raw, s1_raw) {
                        let sr = Rect::new(
                            text_rect.x + r.x - text_scroll_x,
                            text_rect.y + r.y - text_scroll_y,
                            r.w,
                            r.h,
                        );
                        target_cmds.push(DrawCmd::Rect {
                            rect: sr,
                            bg: sel_bg,
                            bg_grad: None,
                            border_width: 0.0,
                            border_color: Color::TRANSPARENT,
                            bd_grad: None,
                            radius: 2.0,
                            corner_radii: [2.0; 4],
                            shadow_blur: 0.0,
                            shadow_color: Color::TRANSPARENT,
                            shape: RectShape::Box,
                            glass: false,
                            cursor_glow: false,
                            ripple: None,
                            shimmer_phase: None,
                            transform: [1.0, 0.0, 0.0, 0.0],
                        });
                    }
                }
            }
        }

        if node.style.selectable {
            let full_text: Option<String> = match &node.payload {
                NodePayload::Text(t) => Some(t.clone()),
                NodePayload::Rich { spans, .. } => {
                    Some(spans.iter().map(|s| s.text.as_str()).collect::<String>())
                }
                _ => None,
            };
            if let (Some(full), Some(ref snap)) = (full_text, &text_snapshot) {
                if self.double_clicked_id == Some(node.id) {
                    if let Some([px, py]) = self.pointer_pos {
                        let hit_b = snap.hit_test_local(px - text_rect.x, py - text_rect.y);
                        let (ws, we) = word_bounds_at_byte(&full, hit_b);
                        self.text_select_anchor = Some((node.id, ws));
                        self.text_select_range = Some((node.id, ws, we));
                    } else {
                        self.text_select_anchor = Some((node.id, 0));
                        self.text_select_range = Some((node.id, 0, full.len()));
                    }
                } else if self.just_pressed_id == Some(node.id) {
                    if let Some([px, py]) = self.pointer_pos {
                        let b = snap.hit_test_local(px - text_rect.x, py - text_rect.y);
                        if self.last_modifiers.shift {
                            let anchor = self
                                .text_select_anchor
                                .filter(|(aid, _)| *aid == node.id)
                                .map_or(0, |(_, a)| a);
                            self.text_select_anchor = Some((node.id, anchor));
                            self.text_select_range = Some((node.id, anchor.min(b), anchor.max(b)));
                        } else {
                            self.text_select_anchor = Some((node.id, b));
                            self.text_select_range = Some((node.id, b, b));
                        }
                    }
                } else if self.pressed_id == Some(node.id) {
                    if let (Some((aid, anchor)), Some([px, py])) =
                        (self.text_select_anchor, self.pointer_pos)
                    {
                        if aid == node.id {
                            let cur = snap.hit_test_local(px - text_rect.x, py - text_rect.y);
                            self.text_select_range =
                                Some((node.id, anchor.min(cur), anchor.max(cur)));
                        }
                    }
                }
                let select_all_pressed = self.focused_id == Some(node.id)
                    && self.pending_key_events.iter().any(|(k, m)| {
                        (m.ctrl || m.super_key) && matches!(k, Key::Char('a') | Key::Char('A'))
                    });
                if select_all_pressed {
                    self.text_select_anchor = Some((node.id, 0));
                    self.text_select_range = Some((node.id, 0, full.len()));
                }
                if let Some((sid, s0, s1)) = self.text_select_range {
                    if sid == node.id && s1 > s0 {
                        let copy_pressed = self.pending_key_events.iter().any(|(k, m)| {
                            (m.ctrl || m.super_key) && matches!(k, Key::Char('c') | Key::Char('C'))
                        });
                        if copy_pressed && self.focused_id == Some(node.id) {
                            if let Some(slice) = full.get(s0.min(full.len())..s1.min(full.len())) {
                                crate::os::clipboard::set_text(slice);
                            }
                        }
                        let pcol = self.theme.primary;
                        let sel_bg =
                            selection_bg.unwrap_or_else(|| Color::rgba(pcol.r, pcol.g, pcol.b, 85));
                        for r in snap.selection_rects_local(s0, s1) {
                            let sr = Rect::new(text_rect.x + r.x, text_rect.y + r.y, r.w, r.h);
                            target_cmds.push(DrawCmd::Rect {
                                rect: sr,
                                bg: sel_bg,
                                bg_grad: None,
                                border_width: 0.0,
                                border_color: Color::TRANSPARENT,
                                bd_grad: None,
                                radius: 2.0,
                                corner_radii: [2.0; 4],
                                shadow_blur: 0.0,
                                shadow_color: Color::TRANSPARENT,
                                shape: RectShape::Box,
                                glass: false,
                                cursor_glow: false,
                                ripple: None,
                                shimmer_phase: None,
                                transform: [1.0, 0.0, 0.0, 0.0],
                            });
                        }
                    }
                }
            }
        }

        match node.payload {
            NodePayload::None => {}
            NodePayload::Image(tex) => {
                let box_rect = Rect::new(
                    node.rect.x + node.style.pad_l,
                    node.rect.y + node.style.pad_t,
                    avail_w,
                    avail_h,
                );
                let [src_w, src_h] = ex_ref
                    .and_then(|e| e.image_size)
                    .or_else(|| self.texture_sizes.get(&tex).copied())
                    .map_or([box_rect.w.max(1.0), box_rect.h.max(1.0)], |[w, h]| {
                        [(w as f32).max(1.0), (h as f32).max(1.0)]
                    });
                let image_fit = ex_ref.map_or(ImageFit::Fill, |e| e.image_fit);
                let image_filter = ex_ref.map_or(TextureFilter::Linear, |e| e.image_filter);
                let image_tint = ex_ref.map_or(Color::WHITE, |e| e.image_tint);
                let (draw_rect, uv) = compute_image_fit_rect_uv(box_rect, src_w, src_h, image_fit);
                target_cmds.push(DrawCmd::Image {
                    rect: draw_rect.snap(self.scale_factor),
                    tex,
                    filter: image_filter,
                    uv,
                    tint: image_tint,
                    border_width,
                    border_color,
                    radius: draw_radius,
                    corner_radii: resolved_corners,
                    shape: node.style.shape,
                    transform: xform,
                });
            }
            NodePayload::Sparkline(samples) => {
                let fg_col = node.style.fg.unwrap_or(self.theme.primary);
                let fill_color = ex_ref.and_then(|e| e.fill_color).or_else(|| {
                    if ex_ref.is_some_and(|e| e.fill_auto) {
                        Some(Color::rgba(
                            fg_col.r,
                            fg_col.g,
                            fg_col.b,
                            (fg_col.a / 5).max(16),
                        ))
                    } else {
                        None
                    }
                });
                let stroke_width = ex_ref.map_or(2.0, |e| e.stroke_width);
                target_cmds.push(DrawCmd::Sparkline {
                    rect: text_rect,
                    samples,
                    color: fg_col,
                    fill_color,
                    stroke_width,
                });
            }
            NodePayload::Segments {
                mut segments,
                normalized,
            } => {
                if let Some(fg_col) = resolved_fg {
                    for seg in &mut segments {
                        let a = ((u16::from(seg.color.a) * u16::from(fg_col.a)) / 255) as u8;
                        seg.color = mul_alpha(Color::rgba(fg_col.r, fg_col.g, fg_col.b, a));
                    }
                } else if eff_opacity < 0.999 {
                    for seg in &mut segments {
                        seg.color = mul_alpha(seg.color);
                    }
                }
                target_cmds.push(DrawCmd::Segments {
                    rect: node.rect,
                    segments,
                    normalized,
                });
            }
            NodePayload::Viewport(vp) => {
                let (mut canvas, scene) = *vp;
                if node.style.svg_fg_tint {
                    let fg_col = node.style.fg.unwrap_or(self.theme.text);
                    for cmd in &mut canvas {
                        match cmd {
                            Canvas2DCmd::Tri { color, .. }
                            | Canvas2DCmd::Segment { color, .. }
                            | Canvas2DCmd::Rect { color, .. } => {
                                *color = fg_col;
                            }
                            _ => {}
                        }
                    }
                }
                target_cmds.push(DrawCmd::Viewport {
                    rect: node.rect,
                    canvas,
                    scene,
                });
            }
            NodePayload::Text(text) => {
                if text.is_empty() {
                    if let Some(ph) = placeholder {
                        if !ph.is_empty() {
                            let ph_col = ex_ref
                                .and_then(|e| e.placeholder_color)
                                .unwrap_or(self.theme.text_muted);
                            target_cmds.push(DrawCmd::Text {
                                rect: text_rect,
                                text: ph,
                                color: mul_alpha(ph_col),
                                size: font_sz,
                                weight: font_weight,
                                mono: node.style.mono,
                                font_family: font_family.clone(),
                                wrap: node.style.wrap,
                                ellipsis: true,
                                align: node.style.text_align,
                                tracking,
                                line_height: node.style.line_height,
                                transform: xform,
                            });
                        }
                    }
                } else {
                    let draw_text_rect =
                        if is_text_input && (text_scroll_x > 0.0 || text_scroll_y > 0.0) {
                            let total_w = text_snapshot
                                .as_ref()
                                .map_or(text_rect.w, |s| s.total_w.max(text_rect.w));
                            let total_h = text_snapshot
                                .as_ref()
                                .map_or(text_rect.h, |s| s.total_h.max(text_rect.h));
                            Rect::new(
                                text_rect.x - text_scroll_x,
                                text_rect.y - text_scroll_y,
                                if node.style.wrap {
                                    text_rect.w
                                } else {
                                    total_w + text_scroll_x
                                },
                                total_h + text_scroll_y,
                            )
                        } else {
                            text_rect
                        };
                    target_cmds.push(DrawCmd::Text {
                        rect: draw_text_rect,
                        text,
                        color: mul_alpha(resolved_fg.unwrap_or(self.theme.text)),
                        size: font_sz,
                        weight: font_weight,
                        mono: node.style.mono,
                        font_family: font_family.clone(),
                        wrap: node.style.wrap,
                        ellipsis: node.style.ellipsis,
                        align: node.style.text_align,
                        tracking,
                        line_height: node.style.line_height,
                        transform: xform,
                    });
                }
            }
            NodePayload::Rich { spans, links } => {
                let link_rects: Vec<(usize, Rect)> = if let Some(m) = measurer.as_deref_mut() {
                    m.measure_rich_link_rects(
                        &spans,
                        text_rect,
                        font_sz,
                        font_family.as_deref(),
                        node.style.wrap,
                        node.style.text_align,
                        tracking,
                        node.style.line_height,
                    )
                } else {
                    let char_w = (font_sz * 0.58).max(1.0);
                    let lh = (font_sz * node.style.line_height.max(0.5)).max(1.0);
                    let mut cursor_x = text_rect.x;
                    let mut cursor_y = text_rect.y;
                    let max_x = if node.style.wrap && text_rect.w > 0.0 {
                        text_rect.x + text_rect.w
                    } else {
                        f32::INFINITY
                    };
                    let mut out = Vec::new();
                    for (si, span) in spans.iter().enumerate() {
                        let sw = span.text.chars().count() as f32 * char_w;
                        if node.style.wrap && cursor_x > text_rect.x && cursor_x + sw > max_x {
                            cursor_x = text_rect.x;
                            cursor_y += lh;
                        }
                        if span.kind == SpanKind::Link {
                            out.push((si, Rect::new(cursor_x, cursor_y, sw.max(8.0), lh)));
                        }
                        cursor_x += sw;
                    }
                    out
                };

                let mut link_idx = 0usize;
                let mut link_overlays: Vec<(Rect, bool, bool)> = Vec::new();
                for (si, lrect_raw) in link_rects {
                    if let (Some(span), Some((link_wid, _))) = (spans.get(si), links.get(link_idx))
                    {
                        let lrect = lrect_raw.snap(self.scale_factor);
                        let link_focused = self.focused_id == Some(*link_wid);
                        let link_hovered = self.hovered_id == Some(*link_wid);
                        if link_hovered || (link_focused && self.focus_visible) {
                            link_overlays.push((
                                lrect,
                                link_hovered,
                                link_focused && self.focus_visible,
                            ));
                        }
                        if in_active_modal {
                            self.pending_modal_focus_ids.push(*link_wid);
                        }
                        self.pending_semantics.push(SemanticNode {
                            id: *link_wid,
                            role: Role::Button,
                            label: span.text.clone(),
                            value: None,
                            bounds: lrect,
                            focused: link_focused,
                            enabled: true,
                            focusable: true,
                            is_overlay,
                        });
                        self.pending_hits.push(HitNode {
                            id: *link_wid,
                            bounds: lrect,
                            clip: active_clip,
                            focusable: true,
                            enabled: true,
                            is_overlay,
                            cursor: Some(CursorIcon::Pointer),
                            inv_xform: None,
                            ripple: false,
                        });
                        link_idx += 1;
                    }
                }

                let target_cmds = if is_overlay {
                    &mut self.draw_list.overlay_cmds
                } else {
                    &mut self.draw_list.base_cmds
                };
                for (lrect, lhov, lfoc) in link_overlays {
                    let pill =
                        Rect::new(lrect.x - 2.0, lrect.y - 1.0, lrect.w + 4.0, lrect.h + 2.0);
                    let pcol = self.theme.primary;
                    target_cmds.push(DrawCmd::Rect {
                        rect: pill,
                        bg: if lhov {
                            Color::rgba(pcol.r, pcol.g, pcol.b, 34)
                        } else {
                            Color::TRANSPARENT
                        },
                        bg_grad: None,
                        border_width: if lfoc { 1.5 } else { 0.0 },
                        border_color: if lfoc {
                            self.theme.focus_ring
                        } else {
                            Color::TRANSPARENT
                        },
                        bd_grad: None,
                        radius: 4.0,
                        corner_radii: [4.0; 4],
                        shadow_blur: 0.0,
                        shadow_color: Color::TRANSPARENT,
                        shape: RectShape::Box,
                        glass: false,
                        cursor_glow: false,
                        ripple: None,
                        shimmer_phase: None,
                        transform: [1.0, 0.0, 0.0, 0.0],
                    });
                }
                target_cmds.push(DrawCmd::RichText {
                    rect: text_rect,
                    spans,
                    default_color: mul_alpha(resolved_fg.unwrap_or(self.theme.text)),
                    code_bg: self.theme.surface_alt,
                    mention_bg: Color::rgba(
                        self.theme.primary.r,
                        self.theme.primary.g,
                        self.theme.primary.b,
                        55,
                    ),
                    link_color: self.theme.primary,
                    size: font_sz,
                    font_family,
                    wrap: node.style.wrap,
                    ellipsis: node.style.ellipsis,
                    align: node.style.text_align,
                    tracking,
                    line_height: node.style.line_height,
                    transform: xform,
                });
            }
        }

        if let Some(crect) = caret_rect {
            let caret_col = ex_ref
                .and_then(|e| e.caret_color)
                .unwrap_or(self.theme.primary);
            let target_cmds = if is_overlay {
                &mut self.draw_list.overlay_cmds
            } else {
                &mut self.draw_list.base_cmds
            };
            target_cmds.push(DrawCmd::Rect {
                rect: crect,
                bg: caret_col,
                bg_grad: None,
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                bd_grad: None,
                radius: 1.0,
                corner_radii: [1.0; 4],
                shadow_blur: 0.0,
                shadow_color: Color::TRANSPARENT,
                shape: node.style.shape,
                glass: false,
                cursor_glow: false,
                ripple: None,
                shimmer_phase: None,
                transform: [1.0, 0.0, 0.0, 0.0],
            });
        }
        if clip_text_inner {
            let target_cmds = if is_overlay {
                &mut self.draw_list.overlay_cmds
            } else {
                &mut self.draw_list.base_cmds
            };
            target_cmds.push(DrawCmd::PopClip);
        }

        if self.scroll_into_view_target == Some(node.id) && !self.active_scroll_stack.is_empty() {
            let nr = node.rect;
            for &(sid, clip_box, ax_x, ax_y) in self.active_scroll_stack.iter().rev() {
                if let Some(sc) = self.scroll_states.get_mut(&sid) {
                    if ax_y && sc.max_y > 0.5 {
                        if nr.y < clip_box.y {
                            let delta = clip_box.y - nr.y + 8.0;
                            sc.target_y = (sc.target_y - delta).clamp(0.0, sc.max_y);
                            sc.spring.target = sc.target_y;
                            self.dirty = true;
                        } else if nr.y + nr.h > clip_box.y + clip_box.h {
                            let delta = (nr.y + nr.h) - (clip_box.y + clip_box.h) + 8.0;
                            sc.target_y = (sc.target_y + delta).clamp(0.0, sc.max_y);
                            sc.spring.target = sc.target_y;
                            self.dirty = true;
                        }
                    }
                    if ax_x && sc.max_x > 0.5 {
                        if nr.x < clip_box.x {
                            let delta = clip_box.x - nr.x + 8.0;
                            sc.target_x = (sc.target_x - delta).clamp(0.0, sc.max_x);
                            sc.spring_x.target = sc.target_x;
                            self.dirty = true;
                        } else if nr.x + nr.w > clip_box.x + clip_box.w {
                            let delta = (nr.x + nr.w) - (clip_box.x + clip_box.w) + 8.0;
                            sc.target_x = (sc.target_x + delta).clamp(0.0, sc.max_x);
                            sc.spring_x.target = sc.target_x;
                            self.dirty = true;
                        }
                    }
                }
            }
            self.scroll_into_view_target = None;
        }

        let should_clip = node.is_scroll || node.style.clip;
        let child_clip = if should_clip {
            let clip_box = if node.is_scroll { text_rect } else { node.rect };
            let clip_rect = match active_clip {
                Some(prev) => prev.intersect(clip_box),
                None => clip_box,
            };
            let target_cmds = if is_overlay {
                &mut self.draw_list.overlay_cmds
            } else {
                &mut self.draw_list.base_cmds
            };
            target_cmds.push(DrawCmd::PushClip(clip_rect));
            Some(clip_rect)
        } else {
            active_clip
        };
        if node.is_scroll {
            self.active_scroll_stack.push((
                node.id,
                text_rect,
                node.scroll_axis_x,
                node.scroll_axis_y,
            ));
        }

        let [x_scale, rot_rad, _, _] = xform;
        let has_xform = (x_scale - 1.0).abs() > 0.001
            || rot_rad.abs() > 0.0001
            || tx_off.abs() > 0.001
            || ty_off.abs() > 0.001;
        let state_fg_override = (node.role == Role::Button
            && (!node.enabled || pressed || hovered)
            && (disabled_fg.is_some() || active_fg.is_some() || hover_fg.is_some()))
        .then_some(resolved_fg)
        .flatten();
        let mut sticky_children = Vec::new();
        let has_z_order = node.kind == AxisKind::ZStack && {
            let mut found = false;
            let mut c = node.first_child;
            while c != NONE_NODE {
                let n = &nodes[c as usize];
                if n.extra != NONE_NODE
                    && self
                        .extra_styles
                        .get(n.extra as usize)
                        .is_some_and(|e| e.z_index != 0)
                {
                    found = true;
                    break;
                }
                c = n.next_sibling;
            }
            found
        };

        self.flush_interacts(idx, 0, child_clip);
        if has_z_order {
            let mut ordered: Vec<(i16, usize, usize)> =
                Vec::with_capacity(node.child_count as usize);
            let mut c = node.first_child;
            let mut pos = 0usize;
            while c != NONE_NODE {
                let cid = c as usize;
                let z = if nodes[cid].extra != NONE_NODE {
                    self.extra_styles
                        .get(nodes[cid].extra as usize)
                        .map_or(0, |e| e.z_index)
                } else {
                    0
                };
                ordered.push((z, pos, cid));
                c = nodes[cid].next_sibling;
                pos += 1;
            }
            ordered.sort_by_key(|&(z, p, _)| (z, p));
            for (_, orig_pos, cid) in ordered {
                if eff_opacity < 0.999 {
                    let co = nodes[cid].style.opacity;
                    nodes[cid].style.opacity = (co * eff_opacity).clamp(0.0, 1.0);
                }
                if let Some(fg_col) = state_fg_override {
                    if nodes[cid].role == Role::Label {
                        nodes[cid].style.fg = Some(fg_col);
                    }
                }
                if has_xform {
                    let p_cx = node.rect.x + node.rect.w * 0.5;
                    let p_cy = node.rect.y + node.rect.h * 0.5;
                    let c_cx = nodes[cid].rect.x + nodes[cid].rect.w * 0.5;
                    let c_cy = nodes[cid].rect.y + nodes[cid].rect.h * 0.5;
                    let dx = c_cx - p_cx;
                    let dy = c_cy - p_cy;
                    let (sn, cs) = rot_rad.sin_cos();
                    let rx = (dx * cs - dy * sn) * x_scale + p_cx;
                    let ry = (dx * sn + dy * cs) * x_scale + p_cy;
                    let cex = if nodes[cid].extra != NONE_NODE {
                        &mut self.extra_styles[nodes[cid].extra as usize]
                    } else {
                        let ni = self.extra_styles.len() as u32;
                        self.extra_styles.push(ExtraStyle::default());
                        nodes[cid].extra = ni;
                        &mut self.extra_styles[ni as usize]
                    };
                    cex.translate[0] += (rx - c_cx) + tx_off;
                    cex.translate[1] += (ry - c_cy) + ty_off;
                    cex.scale *= x_scale;
                    cex.rotate_rad += rot_rad;
                }
                self.emit_node(
                    nodes,
                    cid,
                    is_overlay,
                    child_clip,
                    in_active_modal,
                    measurer,
                );
                self.flush_interacts(idx, orig_pos + 1, child_clip);
            }
        } else {
            let mut child_pos = 0usize;
            let mut cid_u32 = node.first_child;
            while cid_u32 != NONE_NODE {
                let cid = cid_u32 as usize;
                let next = nodes[cid].next_sibling;
                if eff_opacity < 0.999 {
                    let co = nodes[cid].style.opacity;
                    nodes[cid].style.opacity = (co * eff_opacity).clamp(0.0, 1.0);
                }
                if let Some(fg_col) = state_fg_override {
                    if nodes[cid].role == Role::Label {
                        nodes[cid].style.fg = Some(fg_col);
                    }
                }
                if has_xform {
                    let p_cx = node.rect.x + node.rect.w * 0.5;
                    let p_cy = node.rect.y + node.rect.h * 0.5;
                    let c_cx = nodes[cid].rect.x + nodes[cid].rect.w * 0.5;
                    let c_cy = nodes[cid].rect.y + nodes[cid].rect.h * 0.5;
                    let dx = c_cx - p_cx;
                    let dy = c_cy - p_cy;
                    let (sn, cs) = rot_rad.sin_cos();
                    let rx = (dx * cs - dy * sn) * x_scale + p_cx;
                    let ry = (dx * sn + dy * cs) * x_scale + p_cy;
                    let cex = if nodes[cid].extra != NONE_NODE {
                        &mut self.extra_styles[nodes[cid].extra as usize]
                    } else {
                        let ni = self.extra_styles.len() as u32;
                        self.extra_styles.push(ExtraStyle::default());
                        nodes[cid].extra = ni;
                        &mut self.extra_styles[ni as usize]
                    };
                    cex.translate[0] += (rx - c_cx) + tx_off;
                    cex.translate[1] += (ry - c_cy) + ty_off;
                    cex.scale *= x_scale;
                    cex.rotate_rad += rot_rad;
                }
                let is_sticky = node.is_scroll
                    && nodes[cid].extra != NONE_NODE
                    && self
                        .extra_styles
                        .get(nodes[cid].extra as usize)
                        .is_some_and(|e| e.sticky_top.is_some());
                if is_sticky {
                    sticky_children.push(cid);
                } else {
                    self.emit_node(
                        nodes,
                        cid,
                        is_overlay,
                        child_clip,
                        in_active_modal,
                        measurer,
                    );
                }
                child_pos += 1;
                self.flush_interacts(idx, child_pos, child_clip);
                cid_u32 = next;
            }
        }
        for cid in sticky_children {
            self.emit_node(
                nodes,
                cid,
                is_overlay,
                child_clip,
                in_active_modal,
                measurer,
            );
        }

        if node.is_scroll {
            self.active_scroll_stack.pop();
        }
        if should_clip {
            let target_cmds = if is_overlay {
                &mut self.draw_list.overlay_cmds
            } else {
                &mut self.draw_list.base_cmds
            };
            target_cmds.push(DrawCmd::PopClip);
        }

        if node.is_scroll && !node.style.no_scrollbar {
            if let Some(sc) = self.scroll_states.get(&node.id).copied() {
                let both_scroll =
                    node.scroll_axis_x && node.scroll_axis_y && sc.max_x > 0.5 && sc.max_y > 0.5;
                let sb_size = ex_ref.and_then(|e| e.scrollbar_w).unwrap_or(8.0).max(4.0);
                let corner_pad = if both_scroll { sb_size + 2.0 } else { 0.0 };
                let track_col = ex_ref
                    .and_then(|e| e.scrollbar_track)
                    .map(mul_alpha)
                    .unwrap_or_else(|| {
                        mul_alpha(Color::rgba(
                            self.theme.border.r,
                            self.theme.border.g,
                            self.theme.border.b,
                            70,
                        ))
                    });

                if node.scroll_axis_y && sc.max_y > 0.5 && node.rect.h > 16.0 && node.rect.w > 16.0
                {
                    let sb_id = scrollbar_widget_id(node.id);
                    let sb_active =
                        self.hovered_id == Some(sb_id) || self.pressed_id == Some(sb_id);
                    let thumb_base = if sb_active {
                        self.theme.primary
                    } else {
                        Color::rgba(
                            self.theme.text_muted.r,
                            self.theme.text_muted.g,
                            self.theme.text_muted.b,
                            165,
                        )
                    };
                    let thumb_col =
                        mul_alpha(ex_ref.and_then(|e| e.scrollbar_thumb).unwrap_or(thumb_base));
                    let track_w = sb_size;
                    let track_rect = Rect::new(
                        node.rect.x + node.rect.w - track_w - 2.0,
                        node.rect.y + 2.0,
                        track_w,
                        (node.rect.h - 4.0 - corner_pad).max(8.0),
                    )
                    .snap(self.scale_factor);
                    let ratio = (sc.inner_h / sc.total_h.max(1.0)).clamp(0.05, 1.0);
                    let thumb_h = (track_rect.h * ratio).max(20.0).min(track_rect.h);
                    let t = (sc.spring.value / sc.max_y).clamp(0.0, 1.0);
                    let thumb_y = track_rect.y + t * (track_rect.h - thumb_h);
                    let thumb_rect = Rect::new(
                        track_rect.x + 1.0,
                        thumb_y,
                        (track_w - 2.0).max(2.0),
                        thumb_h,
                    )
                    .snap(self.scale_factor);

                    self.pending_scrollbar_rects
                        .insert(node.id, (track_rect, thumb_rect));
                    self.pending_hits.push(HitNode {
                        id: sb_id,
                        bounds: track_rect,
                        clip: active_clip,
                        focusable: false,
                        enabled: node.enabled,
                        is_overlay,
                        cursor: Some(CursorIcon::Pointer),
                        inv_xform: None,
                        ripple: false,
                    });
                    let target_cmds = if is_overlay {
                        &mut self.draw_list.overlay_cmds
                    } else {
                        &mut self.draw_list.base_cmds
                    };
                    for (r, bg, rad) in [
                        (track_rect, track_col, sb_size * 0.5),
                        (thumb_rect, thumb_col, (sb_size - 2.0).max(2.0) * 0.5),
                    ] {
                        target_cmds.push(DrawCmd::Rect {
                            rect: r,
                            bg,
                            bg_grad: None,
                            border_width: 0.0,
                            border_color: Color::TRANSPARENT,
                            bd_grad: None,
                            radius: rad,
                            corner_radii: [rad; 4],
                            shadow_blur: 0.0,
                            shadow_color: Color::TRANSPARENT,
                            shape: RectShape::Box,
                            glass: false,
                            cursor_glow: false,
                            ripple: None,
                            shimmer_phase: None,
                            transform: [1.0, 0.0, 0.0, 0.0],
                        });
                    }
                }
                if node.scroll_axis_x && sc.max_x > 0.5 && node.rect.w > 16.0 && node.rect.h > 16.0
                {
                    let sb_id = if node.scroll_axis_y {
                        hscrollbar_widget_id(node.id)
                    } else {
                        scrollbar_widget_id(node.id)
                    };
                    let sb_active =
                        self.hovered_id == Some(sb_id) || self.pressed_id == Some(sb_id);
                    let thumb_base = if sb_active {
                        self.theme.primary
                    } else {
                        Color::rgba(
                            self.theme.text_muted.r,
                            self.theme.text_muted.g,
                            self.theme.text_muted.b,
                            165,
                        )
                    };
                    let thumb_col =
                        mul_alpha(ex_ref.and_then(|e| e.scrollbar_thumb).unwrap_or(thumb_base));
                    let track_h = sb_size;
                    let track_rect = Rect::new(
                        node.rect.x + 2.0,
                        node.rect.y + node.rect.h - track_h - 2.0,
                        (node.rect.w - 4.0 - corner_pad).max(8.0),
                        track_h,
                    )
                    .snap(self.scale_factor);
                    let ratio = (sc.inner_w / sc.total_w.max(1.0)).clamp(0.05, 1.0);
                    let thumb_w = (track_rect.w * ratio).max(20.0).min(track_rect.w);
                    let t = (sc.spring_x.value / sc.max_x).clamp(0.0, 1.0);
                    let thumb_x = track_rect.x + t * (track_rect.w - thumb_w);
                    let thumb_rect = Rect::new(
                        thumb_x,
                        track_rect.y + 1.0,
                        thumb_w,
                        (track_h - 2.0).max(2.0),
                    )
                    .snap(self.scale_factor);

                    if node.scroll_axis_y {
                        self.pending_hscrollbar_rects
                            .insert(node.id, (track_rect, thumb_rect));
                    } else {
                        self.pending_scrollbar_rects
                            .insert(node.id, (track_rect, thumb_rect));
                    }
                    self.pending_hits.push(HitNode {
                        id: sb_id,
                        bounds: track_rect,
                        clip: active_clip,
                        focusable: false,
                        enabled: node.enabled,
                        is_overlay,
                        cursor: Some(CursorIcon::Pointer),
                        inv_xform: None,
                        ripple: false,
                    });
                    let target_cmds = if is_overlay {
                        &mut self.draw_list.overlay_cmds
                    } else {
                        &mut self.draw_list.base_cmds
                    };
                    for (r, bg, rad) in [
                        (track_rect, track_col, sb_size * 0.5),
                        (thumb_rect, thumb_col, (sb_size - 2.0).max(2.0) * 0.5),
                    ] {
                        target_cmds.push(DrawCmd::Rect {
                            rect: r,
                            bg,
                            bg_grad: None,
                            border_width: 0.0,
                            border_color: Color::TRANSPARENT,
                            bd_grad: None,
                            radius: rad,
                            corner_radii: [rad; 4],
                            shadow_blur: 0.0,
                            shadow_color: Color::TRANSPARENT,
                            shape: RectShape::Box,
                            glass: false,
                            cursor_glow: false,
                            ripple: None,
                            shimmer_phase: None,
                            transform: [1.0, 0.0, 0.0, 0.0],
                        });
                    }
                }
            }
        }
    }
}

fn word_bounds_at_byte(s: &str, byte_pos: usize) -> (usize, usize) {
    if s.is_empty() {
        return (0, 0);
    }
    let mut pos = byte_pos.min(s.len());
    while pos > 0 && !s.is_char_boundary(pos) {
        pos -= 1;
    }
    let is_w = |c: char| c.is_alphanumeric() || c == '_';
    let Some(ch) = s[pos..]
        .chars()
        .next()
        .or_else(|| s[..pos].chars().next_back())
    else {
        return (0, 0);
    };
    let target = is_w(ch);
    let mut start = pos;
    for (i, c) in s[..pos].char_indices().rev() {
        if is_w(c) == target && c != '\n' {
            start = i;
        } else {
            break;
        }
    }
    let mut end = pos;
    for (rel, c) in s[pos..].char_indices() {
        if is_w(c) == target && c != '\n' {
            end = pos + rel + c.len_utf8();
        } else {
            break;
        }
    }
    (start, end)
}

fn compute_image_fit_rect_uv(
    box_rect: Rect,
    src_w: f32,
    src_h: f32,
    fit: ImageFit,
) -> (Rect, [f32; 4]) {
    if box_rect.w <= 0.0 || box_rect.h <= 0.0 || src_w <= 0.0 || src_h <= 0.0 {
        return (box_rect, [0.0, 0.0, 1.0, 1.0]);
    }
    match fit {
        ImageFit::Fill => (box_rect, [0.0, 0.0, 1.0, 1.0]),
        ImageFit::Contain => {
            let scale = (box_rect.w / src_w).min(box_rect.h / src_h);
            let dw = src_w * scale;
            let dh = src_h * scale;
            let dx = box_rect.x + (box_rect.w - dw) * 0.5;
            let dy = box_rect.y + (box_rect.h - dh) * 0.5;
            (Rect::new(dx, dy, dw, dh), [0.0, 0.0, 1.0, 1.0])
        }
        ImageFit::Cover => {
            let src_aspect = src_w / src_h;
            let box_aspect = box_rect.w / box_rect.h;
            let uv = if src_aspect > box_aspect {
                let u_span = (box_aspect / src_aspect).clamp(0.0, 1.0);
                let u0 = (1.0 - u_span) * 0.5;
                [u0, 0.0, 1.0 - u0, 1.0]
            } else {
                let v_span = (src_aspect / box_aspect).clamp(0.0, 1.0);
                let v0 = (1.0 - v_span) * 0.5;
                [0.0, v0, 1.0, 1.0 - v0]
            };
            (box_rect, uv)
        }
    }
}
