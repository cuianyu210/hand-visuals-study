extends SceneTree

var table: Node
var failures: Array[String] = []


func _initialize() -> void:
    run.call_deferred()


func check(condition: bool, message: String) -> void:
    if not condition:
        failures.append(message)
        push_error(message)


func move_pointer(position: Vector2) -> void:
    var event := InputEventMouseMotion.new()
    event.position = position
    root.push_input(event, true)
    await process_frame


func button(position: Vector2, pressed: bool) -> void:
    var event := InputEventMouseButton.new()
    event.button_index = MOUSE_BUTTON_LEFT
    event.position = position
    event.pressed = pressed
    root.push_input(event, true)
    await process_frame


func key(code: Key) -> void:
    var event := InputEventKey.new()
    event.keycode = code
    event.pressed = true
    root.push_input(event, true)
    await process_frame


func run() -> void:
    table = load("res://main.tscn").instantiate()
    root.add_child(table)
    await process_frame
    var state: String = table.summary()
    print(state)
    if state.begins_with("stage=0"):
        check(state.contains("cards=1"), "Starter must have exactly one card")
        check(table.card_position(0) == Vector2(640, 560), "Starter card must be centered")
    elif state.begins_with("stage=5"):
        check(state.contains("cards=5"), "Final checkpoint must start with five cards")
        await move_pointer(table.card_position(2))
        await create_timer(0.2).timeout
        check(table.summary().contains("focused=Some(2)"), "Hover must focus the middle card")
        check(table.card_position(2).y < 510, "Focused card must visibly lift")
        await button(table.card_position(2), true)
        await move_pointer(Vector2(640, 220))
        check(table.summary().contains("dragging=true"), "Press must start a drag")
        await button(Vector2(640, 220), false)
        state = table.summary()
        check(state.contains("cards=4") and state.contains("played=1") and state.contains("energy=0"),
            "Valid drop must remove one card and consume its cost")
        await create_timer(0.3).timeout
        await button(table.card_position(0), true)
        await move_pointer(Vector2(640, 220))
        await button(Vector2(640, 220), false)
        state = table.summary()
        check(state.contains("cards=4") and state.contains("played=1"), "Blocked drop must restore the card")
        check(table.card_feedback(0).y > 0, "Blocked drop must trigger an event pulse")
        await create_timer(0.75).timeout
        check(table.card_feedback(0) == Vector2.ZERO, "Blocked card pulse must expire without an outline")
        await key(KEY_E)
        await key(KEY_F)
        check(table.card_feedback(0).x == 1 and table.card_feedback(0).y > 0,
            "Refill and pulse must both be visible")
        await create_timer(0.75).timeout
        check(table.card_feedback(0) == Vector2(1, 0), "Event expiry must preserve availability outline")
        await key(KEY_R)
        await button(table.card_position(2), true)
        await move_pointer(Vector2(640, 220))
        await key(KEY_ESCAPE)
        check(table.summary().contains("dragging=false") and table.summary().contains("cards=5"),
            "Escape must cancel without removing a card")
        await create_timer(0.3).timeout
        await button(table.card_position(2), true)
        table.notification(1005) # NOTIFICATION_WM_WINDOW_FOCUS_OUT
        check(table.summary().contains("dragging=false"), "Window focus loss must cancel dragging")
    else:
        failures.append("Smoke test expects checkpoint 00 or 05")
    for argument in OS.get_cmdline_user_args():
        if argument.begins_with("--capture="):
            await move_pointer(table.card_position(2 if state.begins_with("stage=5") else 0))
            await create_timer(0.3).timeout
            await RenderingServer.frame_post_draw
            var capture_path := argument.trim_prefix("--capture=")
            var image := root.get_texture().get_image()
            check(image.save_png(capture_path) == OK, "Viewport capture must save successfully")
            print("Captured viewport: ", capture_path)
    print("Engine smoke: ", "PASS" if failures.is_empty() else "FAIL", " (", failures.size(), " failures)")
    table.queue_free()
    await process_frame
    quit(0 if failures.is_empty() else 1)
