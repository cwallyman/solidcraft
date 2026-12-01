# SolidCraft iPad preference review

The shared preferences registry contains 333 current fields plus a separate legacy layout block. Some fields store choices, permissions or history internally. The count describes saved fields, not visible switches. This review uses the Git index copy of crates/ui-egui/src/prefs.rs and the native port described in docs/ios.md. It is a proposed iPad interface, based on source inspection.

## iPad Start screen

Keep the existing SolidCraft Start screen and remove the full-width SolidCraft toolbar while Start is visible. Place the sidebar and Start content directly below the iPadOS status bar, reclaiming the toolbar’s height. Keep Back to Design, New, Open, Recover, Preferences, Recent and Samples in their existing locations within the page. Apply this as the Start screen layout without adding a preference.

## Modeling workspace

Give the canvas one toolbar, one orientation control, and an on-demand panel for Items and History. Selecting a sketch profile should surface Extrude. Opening Extrude should show the operation, distance and confirmation together. Keep alternative tools reachable through the tool library.

## Controls outside the registry

• Put grid, shadow, perspective, display style and pick mode in View or Selection. Put auto-project and construction geometry in Sketch.

• Keep autosave and recovery available. Remove the timing control only after verifying background saves, interruptions and recovery on hardware.

• Put key bindings with hardware keyboard commands. Keep toolbar favorites near the tool library. Leave desktop profile and panel-layout management out of the first iPad layout.

• Keep report previews, data deletion and consent in Privacy wherever reporting is supported.

## Field inventory

Each row groups exact source keys with the same proposed treatment. Moving a choice keeps the corresponding SolidCraft operation available. Existing files and saved grants should retain their meaning.

### General

| Proposed treatment | SolidCraft fields |
|---|---|
| Move to Files, with visible save and recovery status | `show_home_on_startup`, `reopen_designs`, `save_prompt_one_at_a_time`, `open_designs`, `keep_unsaved_in_browser`, `keep_unsaved_also_asks` |
| Show with pointer or keyboard controls | `right_click_confirms`, `dialog_first_letter_buttons` |
| Move to community links in Help | `show_donate_button`, `show_discord_button` |
| Keep in diagnostics or use a device-tested internal policy | `max_step_file_mb`, `max_design_file_mb` |
| Move to Import, Export, or Print | `freecad_history`, `cadmpeg_import`, `print_face_highlight`, `keep_print_faces` |
| Keep explicit permission or file-access management | `network_locations`, `network_hosts`, `linked_file_folders` |

### Layout

| Proposed treatment | SolidCraft fields |
|---|---|
| Use one adaptive workspace layout | `show_document_browser`, `library_thumbnail_size`, `layout`, `live_panel_drag_preview`, `navigation_bar`, `ribbon_labels`, `persistent_ribbon_pressed`, `sketch_tab_always` |
| Use one adaptive workspace layout | `keep_work_on_tab_switch`, `remember_toolbar_tab`, `ribbon_reveal`, `ribbon_tabs_only`, `pinned_constraints_in_grid`, `tab_double_click_renames`, `design_views_as_tabs`, `show_design_view_switcher` |
| Use one adaptive workspace layout | `clear_view_tabs`, `workspace_follows_view`, `design_sub_tab_sheets`, `design_sub_tab_render`, `design_reuse_views`, `design_reopen_views`, `pop_out_window_defaults`, `dialog_buttons` |
| Use one adaptive workspace layout | `toast_place`, `operations_panel`, `file_operations_wait`, `hidden_toolbar_tabs`, `ribbon_icon_grid`, `construct_menu_groups`, `ribbon_menus_follow_hover`, `ribbon_menus_skip_pinned` |
| Use one adaptive workspace layout | `view_confirm_corner`, `status_bar`, `history_in_browser`, `drawing_sheet_dock`, `drawing_panel_side`, `drawing_panel_width`, `history_sketches`, `history_play_button` |
| Use one adaptive workspace layout | `history_folder_kind_icon`, `history_steps_component`, `history_group_joints`, `history_bar_groups`, `timeline_origin_bodies`, `browser_bodies_folders`, `browser_eye_left`, `browser_components_open` |
| Use one adaptive workspace layout | `browser_body_features`, `browser_rows_start_closed` |
| Hide desktop integration on this port | `windows_smooth_window_drag` |

### Design

| Proposed treatment | SolidCraft fields |
|---|---|
| Keep accessible in Settings | `default_units` |
| Move to document or task options | `default_projection`, `part_drawing_template`, `assembly_drawing_template`, `drawing_sheet_colour`, `drawing_sheet_backdrop`, `drawing_sheets_visibility`, `drawing_calibration`, `length_decimals` |
| Move to document or task options | `angle_decimals`, `parameter_list_rows`, `step_values`, `value_boxes_in_view`, `update_changed_links`, `double_click_components`, `insert_lists_open_designs`, `joint_drag_trackball` |
| Move to document or task options | `names_from_file`, `origin_plane_names`, `up_axis`, `browser_hover_shows_origin` |
| Keep in diagnostics or use a device-tested internal policy | `validation` |
| Move to Import, Export, or Print | `offer_stand_up`, `stand_up_unknown`, `remember_stand_up`, `reuse_imports`, `heal_tolerance_defects`, `export_name`, `glb_export_hierarchy` |
| Move to View or the active analysis | `hide_origin`, `origin_axes_across_view` |

### Navigation

| Proposed treatment | SolidCraft fields |
|---|---|
| Show with pointer or keyboard controls | `nav`, `right_drag_orbits`, `orbit_cursor_wrap`, `mouse_gestures`, `zoom_reverse`, `maya_horizontal_zoom`, `browser_arrow_keys`, `zoom_to_cursor` |
| Show with pointer or keyboard controls | `wheel_zoom_speed`, `smooth_wheel_zoom`, `browser_scroll_wheel`, `trackpad_pan`, `trackpad_zoom_modifier`, `pan_reverse_x`, `pan_reverse_y`, `orbit_reverse` |
| Show with pointer or keyboard controls | `trackpad_twist_turns`, `nav_button_map`, `middle_double_click` |
| Use one consistent touch navigation scheme | `touchscreen_navigation`, `free_orbit`, `free_orbit_upright`, `nav_drag_keeps_mode`, `mark_orbit_point`, `upright_orbit_unrolls`, `navigator_style`, `navigator_texture` |
| Use one consistent touch navigation scheme | `navigator_arrows`, `navigator_home`, `radial_context_menu`, `quick_menu_after_selection`, `orbit_around`, `orbit_cursor`, `zoom_stop_at_model`, `browser_wheel_hint_dismissed` |
| Use one consistent touch navigation scheme | `keep_hover_while_navigating`, `look_at_speed`, `navigator_fit`, `invert_navigator_arrows`, `invert_curved_roll_arrows`, `home_fit_size` |
| Follow iPadOS, with an accessible override where needed | `look_at_anim` |

### Security

| Proposed treatment | SolidCraft fields |
|---|---|
| Keep explicit in Security or reporting | `sign_saved_designs`, `signing_key`, `trusted_signing_keys`, `verify_opened_designs`, `report_on_github` |

### Tools

| Proposed treatment | SolidCraft fields |
|---|---|
| Move to the active tool | `direct_interaction`, `measure_axis_distances`, `snap_points`, `assembly_move_handles`, `joint_rotation_coarse`, `joint_rotation_fine`, `extrude_arrow_face_stops`, `extrude_auto_to_object` |
| Move to the active tool | `extrude_start`, `extrude_custom_distance`, `extrude_view_isometric`, `extrude_view_return`, `auto_operation`, `remember_dialog_values`, `hole_snaps`, `hole_moves` |
| Move to the active tool | `hole_several`, `hole_group`, `placement_handles`, `drive_joints_ghost`, `move_drag_highlights` |
| Preserve compatibility in the feature or document | `fillet_legacy_radius` |

### 3D mouse

| Proposed treatment | SolidCraft fields |
|---|---|
| Omit from this iPad port | `space_mouse_enabled`, `space_mouse_in_view`, `space_mouse_model_pivot`, `space_mouse_sketch_orbit`, `space_mouse_speed`, `space_mouse_reverse`, `space_mouse_axis_speed`, `space_mouse_axis_source` |
| Omit from this iPad port | `space_mouse_driver`, `space_mouse_ghost_position`, `space_mouse_offer_never`, `nav_bridge_enabled`, `nav_bridge_port` |

### Additional saved state and feature options

| Proposed treatment | SolidCraft fields |
|---|---|
| Remember internally or alongside the owning feature | `space_mouse_calibrations`, `space_mouse_buttons`, `space_mouse_offered`, `parameters_apply_live`, `custom_themes`, `view_window_setups`, `render_shots_strip`, `render_library_favorites` |
| Remember internally or alongside the owning feature | `render_library_recent`, `stand_up_answers`, `extrude_last_distance`, `sketch_variants`, `hole_presets`, `personal_sheet_rules`, `slicer_resend_hint_seen`, `agents` |
| Remember internally or alongside the owning feature | `agent_default`, `agent_last`, `agent_models`, `agent_instructions`, `frame_images_in_sketch` |
| Move to View or the active analysis | `grid_follows_view`, `vertex_markers` |
| Follow iPadOS, with an accessible override where needed | `language` |
| Hide desktop integration on this port | `check_updates`, `update`, `send_slicer`, `slicer_single_instance`, `custom_slicers` |
| Keep explicit permission or file-access management | `usage_statistics`, `easyprint_consent`, `agent_always_allow`, `plugin_grants` |
| Move to Import, Export, or Print | `save_mesh_format`, `view_dxf_dashed`, `view_dxf_tolerance`, `view_dxf_zero`, `export_selects_only_body`, `save_mesh_quality` |

### Graphics

| Proposed treatment | SolidCraft fields |
|---|---|
| Use an automatic display default | `msaa`, `window_system`, `graphics_backend`, `graphics_adapter`, `ambient_occlusion`, `ground_shadow_follows_model`, `dark_parts_shading`, `viewport_material_finish` |
| Use an automatic display default | `preview_tint_new_faces`, `cut_preview_tint`, `display_quality`, `supersampling`, `supersampling_adaptive`, `viewport_analysis_status`, `escape_closes_analyses`, `viewport_section_status` |
| Use an automatic display default | `viewport_status_details`, `viewport_status_summary` |
| Move to View or the active analysis | `single_surface_analysis`, `cosmetic_threads`, `section_hatch`, `reference_geometry_through_bodies`, `show_selected_hidden_edges`, `sketch_halo`, `joint_symbols`, `highlight_moving_joints` |
| Move to View or the active analysis | `show_view_angles`, `perspective_fov`, `quick_measure` |
| Keep in diagnostics or use a device-tested internal policy | `render_previous_geometry_budget`, `render_legacy_image_defaults`, `render_legacy_memory_admission`, `show_frame_rate`, `profile_operations`, `frame_rate_details` |

### Appearance

| Proposed treatment | SolidCraft fields |
|---|---|
| Follow iPadOS, with an accessible override where needed | `theme`, `theme_day`, `theme_night`, `theme_follow`, `ui_scale`, `ui_font` |
| Use the iPad appearance defaults | `background_image`, `viewport_theme`, `viewport_background`, `logo_accent`, `theme_options` |
| Keep accessible in Settings | `color_vision` |

### Assistant

| Proposed treatment | SolidCraft fields |
|---|---|
| Show in optional Assistant setup | `ai_features`, `ai_toolbar_button`, `agent_off_thread`, `agent_chat_open_at_start`, `agent_thinking_folded`, `agent_chat_turn_limit` |
| Hide desktop integration on this port | `agent_control`, `agent_control_port`, `connect_ai_apps`, `agent_connect_at_start`, `agent_chat_popped`, `agent_chat_window`, `mcp_compact` |
| Keep explicit permission or file-access management | `ai_permissions`, `agent_permissions` |

### Sketch

| Proposed treatment | SolidCraft fields |
|---|---|
| Move to Sketch options | `suppress_sketch_snap`, `sketch_tracking_guides`, `sketch_tracking_points`, `sketch_recent_snap`, `sketch_square_rectangles`, `sketch_align_points`, `sketch_snap_to_visible_grid`, `project_options_dialog` |
| Move to Sketch options | `sketch_construction_lines`, `sketch_mirror_auto_line`, `sketch_open_look_at`, `sketch_face_activates_part`, `sketch_exit_view`, `sketch_auto_dimensions`, `sketch_auto_locate`, `center_arc_follows_cursor` |
| Move to Sketch options | `line_drag_draws_one`, `select_hidden_edges`, `select_other_hidden`, `dimension_input`, `dimension_step_mm`, `dimension_step_deg`, `prefer_free_sketch_points`, `select_3d_curve_points` |
| Move to Sketch options | `hide_constraint_glyphs_zoomed_out`, `ellipse_axes` |
| Keep in diagnostics or use a device-tested internal policy | `max_sketch_points` |
| Show with pointer or keyboard controls | `manipulator_free_alt`, `shortcut_again_ends_tool`, `shortcut_cycles_modes`, `selection_shift_add_only` |
| Use a consistent sketch interaction | `sketch_state_icons`, `construction_line_classic`, `ribbon_click_ends_tool`, `escape_twice_finishes_sketch`, `line_hover_tangent_arc`, `sketch_cursor_coordinates` |
| Keep accessible in Settings | `dimension_text_scale`, `dimension_colour`, `pencil_mode`, `sketch_conflict_colour`, `constraint_glyph_scale` |
| Preserve compatibility in the feature or document | `first_dimension_scales`, `first_dimension_scales_about_origin` |

### Shortcuts

| Proposed treatment | SolidCraft fields |
|---|---|
| Show with keyboard controls | `sketch_keys_only` |

### Plugins

| Proposed treatment | SolidCraft fields |
|---|---|
| Omit from this iPad port | `disabled_plugins`, `plugin_remember_dialog_position`, `plugin_max_fuel`, `plugin_max_memory_mib` |
