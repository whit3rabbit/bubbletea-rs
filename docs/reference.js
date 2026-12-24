const reference = [
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n<span class=\"hljs-keyword\">use</span> std::time::Duration;\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span>;\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> {};\n        <span class=\"hljs-comment\">// Execute multiple operations concurrently</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">batch</span>(<span class=\"hljs-built_in\">vec!</span>[\n            command::<span class=\"hljs-title function_ invoke__\">window_size</span>(),  <span class=\"hljs-comment\">// Get window dimensions</span>\n            command::<span class=\"hljs-title function_ invoke__\">tick</span>(Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">1</span>), |_| {\n                <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-string\">&quot;InitialTickMsg&quot;</span>) <span class=\"hljs-keyword\">as</span> Msg\n            }),\n            command::<span class=\"hljs-title function_ invoke__\">hide_cursor</span>(),  <span class=\"hljs-comment\">// Hide the cursor</span>\n        ]);\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(cmd))\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-string\">&quot;Loading...&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n    }\n}",
  "name": "batch",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn batch(cmds: Vec<Cmd>) -> Cmd",
  "description": "Creates a command that executes a batch of commands concurrently.",
  "methods": []
 },
 {
  "name": "cancel_all_timers",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn cancel_all_timers() -> Cmd",
  "description": "Creates a command that cancels all active timers.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, KeyCode, Model, Msg, KeyMsg};\n<span class=\"hljs-keyword\">use</span> std::time::Duration;\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    timer_id: <span class=\"hljs-type\">Option</span>&lt;<span class=\"hljs-type\">u64</span>&gt;,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        (<span class=\"hljs-keyword\">Self</span> { timer_id: <span class=\"hljs-title function_ invoke__\">Some</span>(<span class=\"hljs-number\">123</span>) }, <span class=\"hljs-literal\">None</span>)\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-comment\">// Cancel timer when user presses &#x27;s&#x27; for stop</span>\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(key_msg) = msg.downcast_ref::&lt;KeyMsg&gt;() {\n            <span class=\"hljs-keyword\">if</span> key_msg.key == KeyCode::<span class=\"hljs-title function_ invoke__\">Char</span>(<span class=\"hljs-string\">&#x27;s&#x27;</span>) {\n                <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(id) = <span class=\"hljs-keyword\">self</span>.timer_id {\n                    <span class=\"hljs-keyword\">self</span>.timer_id = <span class=\"hljs-literal\">None</span>;\n                    <span class=\"hljs-keyword\">return</span> <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">cancel_timer</span>(id));\n                }\n            }\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">self</span>.timer_id.<span class=\"hljs-title function_ invoke__\">is_some</span>() {\n            <span class=\"hljs-string\">&quot;Timer running. Press &#x27;s&#x27; to stop.&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n        } <span class=\"hljs-keyword\">else</span> {\n            <span class=\"hljs-string\">&quot;Timer stopped.&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n        }\n    }\n}",
  "name": "cancel_timer",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn cancel_timer(timer_id: u64) -> Cmd",
  "description": "Creates a command that cancels a specific timer.",
  "methods": []
 },
 {
  "name": "clear_screen",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn clear_screen() -> Cmd",
  "description": "Creates a command that clears the terminal screen.",
  "methods": []
 },
 {
  "name": "cmd",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn cmd<Fut>(fut: Fut) -> Cmd\nwhere\n    Fut: Future<Output = Option<Msg>> + Send + 'static,",
  "description": "Wraps an arbitrary async future returning Option<Msg> as a Cmd.",
  "methods": []
 },
 {
  "name": "disable_bracketed_paste",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn disable_bracketed_paste() -> Cmd",
  "description": "Creates a command that disables bracketed paste mode.",
  "methods": []
 },
 {
  "name": "disable_mouse",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn disable_mouse() -> Cmd",
  "description": "Creates a command that disables mouse reporting.",
  "methods": []
 },
 {
  "name": "disable_report_focus",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn disable_report_focus() -> Cmd",
  "description": "Creates a command that disables focus reporting.",
  "methods": []
 },
 {
  "name": "enable_bracketed_paste",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn enable_bracketed_paste() -> Cmd",
  "description": "Creates a command that enables bracketed paste mode.",
  "methods": []
 },
 {
  "name": "enable_mouse_all_motion",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn enable_mouse_all_motion() -> Cmd",
  "description": "Creates a command that enables all mouse motion reporting.",
  "methods": []
 },
 {
  "name": "enable_mouse_cell_motion",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn enable_mouse_cell_motion() -> Cmd",
  "description": "Creates a command that enables mouse cell motion reporting.",
  "methods": []
 },
 {
  "name": "enable_report_focus",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn enable_report_focus() -> Cmd",
  "description": "Creates a command that enables focus reporting.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span>;\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> {};\n        <span class=\"hljs-comment\">// Enter alternate screen on startup</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">batch</span>(<span class=\"hljs-built_in\">vec!</span>[\n            command::<span class=\"hljs-title function_ invoke__\">enter_alt_screen</span>(),\n            command::<span class=\"hljs-title function_ invoke__\">hide_cursor</span>(),\n        ]);\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(cmd))\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-string\">&quot;TUI Application&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n    }\n}",
  "name": "enter_alt_screen",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn enter_alt_screen() -> Cmd",
  "description": "Creates a command that enters the alternate screen buffer.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n<span class=\"hljs-keyword\">use</span> std::time::Duration;\n\n<span class=\"hljs-meta\">#[derive(Debug)]</span>\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">ClockTickMsg</span>;\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    time_elapsed: Duration,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> { time_elapsed: Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">0</span>) };\n        <span class=\"hljs-comment\">// Start a timer that fires every second</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">every</span>(Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">1</span>), |_| {\n            <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(ClockTickMsg) <span class=\"hljs-keyword\">as</span> Msg\n        });\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(cmd))\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> msg.downcast_ref::&lt;ClockTickMsg&gt;().<span class=\"hljs-title function_ invoke__\">is_some</span>() {\n            <span class=\"hljs-keyword\">self</span>.time_elapsed += Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">1</span>);\n            <span class=\"hljs-comment\">// No need to re-arm - it keeps firing automatically</span>\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Time elapsed: {:?}&quot;</span>, <span class=\"hljs-keyword\">self</span>.time_elapsed)\n    }\n}",
  "name": "every",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn every<F>(duration: Duration, f: F) -> Cmd\nwhere\n    F: Fn(Duration) -> Msg + Send + 'static,",
  "description": "Creates a command that produces messages repeatedly at a regular interval.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n<span class=\"hljs-keyword\">use</span> std::time::Duration;\n\n<span class=\"hljs-meta\">#[derive(Debug)]</span>\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">AnimationFrameMsg</span>;\n\n<span class=\"hljs-meta\">#[derive(Debug)]</span>\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">StartAnimationMsg</span>(<span class=\"hljs-type\">u64</span>); <span class=\"hljs-comment\">// Contains timer ID</span>\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    animation_timer_id: <span class=\"hljs-type\">Option</span>&lt;<span class=\"hljs-type\">u64</span>&gt;,\n    is_animating: <span class=\"hljs-type\">bool</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> {\n            animation_timer_id: <span class=\"hljs-literal\">None</span>,\n            is_animating: <span class=\"hljs-literal\">false</span>,\n        };\n        <span class=\"hljs-comment\">// Start animation timer and get its ID</span>\n        <span class=\"hljs-keyword\">let</span> (cmd, timer_id) = command::<span class=\"hljs-title function_ invoke__\">every_with_id</span>(\n            Duration::<span class=\"hljs-title function_ invoke__\">from_millis</span>(<span class=\"hljs-number\">16</span>), <span class=\"hljs-comment\">// ~60 FPS</span>\n            |_| <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(AnimationFrameMsg) <span class=\"hljs-keyword\">as</span> Msg\n        );\n        <span class=\"hljs-comment\">// Send a message with the timer ID so we can store it</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">batch</span> = command::<span class=\"hljs-title function_ invoke__\">batch</span>(<span class=\"hljs-built_in\">vec!</span>[\n            cmd,\n            <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">pin</span>(<span class=\"hljs-keyword\">async</span> <span class=\"hljs-keyword\">move</span> {\n                <span class=\"hljs-title function_ invoke__\">Some</span>(<span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-title function_ invoke__\">StartAnimationMsg</span>(timer_id)) <span class=\"hljs-keyword\">as</span> Msg)\n            }),\n        ]);\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(batch))\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(start_msg) = msg.downcast_ref::&lt;StartAnimationMsg&gt;() {\n            <span class=\"hljs-keyword\">self</span>.animation_timer_id = <span class=\"hljs-title function_ invoke__\">Some</span>(start_msg.<span class=\"hljs-number\">0</span>);\n            <span class=\"hljs-keyword\">self</span>.is_animating = <span class=\"hljs-literal\">true</span>;\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">self</span>.is_animating {\n            <span class=\"hljs-string\">&quot;Animating...&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n        } <span class=\"hljs-keyword\">else</span> {\n            <span class=\"hljs-string\">&quot;Stopped&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n        }\n    }\n}",
  "name": "every_with_id",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn every_with_id<F>(duration: Duration, f: F) -> (Cmd, u64)\nwhere\n    F: Fn(Duration) -> Msg + Send + 'static,",
  "description": "Creates a command that produces messages repeatedly at a regular interval with cancellation support.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n<span class=\"hljs-keyword\">use</span> std::process::Command;\n\n<span class=\"hljs-meta\">#[derive(Debug)]</span>\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">GitStatusMsg</span>(<span class=\"hljs-type\">String</span>);\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    git_status: <span class=\"hljs-type\">String</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> { git_status: <span class=\"hljs-type\">String</span>::<span class=\"hljs-title function_ invoke__\">new</span>() };\n        <span class=\"hljs-comment\">// Run git status command</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-keyword\">mut </span><span class=\"hljs-variable\">cmd</span> = Command::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-string\">&quot;git&quot;</span>);\n        cmd.<span class=\"hljs-title function_ invoke__\">arg</span>(<span class=\"hljs-string\">&quot;status&quot;</span>).<span class=\"hljs-title function_ invoke__\">arg</span>(<span class=\"hljs-string\">&quot;--short&quot;</span>);\n         \n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">exec_cmd</span> = command::<span class=\"hljs-title function_ invoke__\">exec_process</span>(cmd, |result| {\n            <span class=\"hljs-keyword\">match</span> result {\n                <span class=\"hljs-title function_ invoke__\">Ok</span>(output) =&gt; {\n                    <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">status</span> = <span class=\"hljs-type\">String</span>::<span class=\"hljs-title function_ invoke__\">from_utf8_lossy</span>(&amp;output.stdout).<span class=\"hljs-title function_ invoke__\">to_string</span>();\n                    <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-title function_ invoke__\">GitStatusMsg</span>(status)) <span class=\"hljs-keyword\">as</span> Msg\n                }\n                <span class=\"hljs-title function_ invoke__\">Err</span>(e) =&gt; {\n                    <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-title function_ invoke__\">GitStatusMsg</span>(<span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Error: {}&quot;</span>, e))) <span class=\"hljs-keyword\">as</span> Msg\n                }\n            }\n        });\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(exec_cmd))\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(<span class=\"hljs-title function_ invoke__\">GitStatusMsg</span>(status)) = msg.downcast_ref::&lt;GitStatusMsg&gt;() {\n            <span class=\"hljs-keyword\">self</span>.git_status = status.<span class=\"hljs-title function_ invoke__\">clone</span>();\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Git status:\\n{}&quot;</span>, <span class=\"hljs-keyword\">self</span>.git_status)\n    }\n}",
  "name": "exec_process",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn exec_process<F>(cmd: Command, f: F) -> Cmd\nwhere\n    F: FnOnce(Result<Output, Error>) -> Msg + Send + 'static,",
  "description": "Creates a command that executes an external process.",
  "methods": []
 },
 {
  "name": "exit_alt_screen",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn exit_alt_screen() -> Cmd",
  "description": "Creates a command that exits the alternate screen buffer.",
  "methods": []
 },
 {
  "name": "hide_cursor",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn hide_cursor() -> Cmd",
  "description": "Creates a command that hides the terminal cursor.",
  "methods": []
 },
 {
  "name": "interrupt",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn interrupt() -> Cmd",
  "description": "Creates a command that interrupts the application.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    has_error: <span class=\"hljs-type\">bool</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        (<span class=\"hljs-keyword\">Self</span> { has_error: <span class=\"hljs-literal\">false</span> }, <span class=\"hljs-literal\">None</span>)\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-comment\">// Force kill on critical error</span>\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">self</span>.has_error {\n            <span class=\"hljs-keyword\">return</span> <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">kill</span>());\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-string\">&quot;Running...&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n    }\n}",
  "name": "kill",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn kill() -> Cmd",
  "description": "Creates a command that kills the application immediately.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Msg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">LoadedMsg</span>(<span class=\"hljs-type\">u32</span>);\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">msg</span>(<span class=\"hljs-title function_ invoke__\">LoadedMsg</span>(<span class=\"hljs-number\">42</span>));",
  "name": "msg",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn msg<M: Any + Send + 'static>(m: M) -> Cmd",
  "description": "Wraps a message value directly as a Cmd without boilerplate.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::command;\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">Loaded</span>(<span class=\"hljs-type\">usize</span>);\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">perform</span>(<span class=\"hljs-keyword\">async</span> { <span class=\"hljs-number\">42usize</span> }, Loaded);",
  "name": "perform",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn perform<Fut, T, F, M>(fut: Fut, f: F) -> Cmd\nwhere\n    Fut: Future<Output = T> + Send + 'static,\n    F: FnOnce(T) -> M + Send + 'static,\n    M: Any + Send + 'static,",
  "description": "Runs an async future and converts its result into a message.",
  "methods": []
 },
 {
  "name": "printf",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn printf(s: String) -> Cmd",
  "description": "Creates a command that prints formatted text to the terminal.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    debug_mode: <span class=\"hljs-type\">bool</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        (<span class=\"hljs-keyword\">Self</span> { debug_mode: <span class=\"hljs-literal\">true</span> }, <span class=\"hljs-literal\">None</span>)\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">self</span>.debug_mode {\n            <span class=\"hljs-comment\">// Note: In practice, msg doesn&#x27;t implement Debug by default</span>\n            <span class=\"hljs-comment\">// This is just for demonstration</span>\n            <span class=\"hljs-keyword\">return</span> <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">println</span>(\n                <span class=\"hljs-string\">&quot;Received a message&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n            ));\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-string\">&quot;Debug mode active&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n    }\n}",
  "name": "println",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn println(s: String) -> Cmd",
  "description": "Creates a command that prints a line to the terminal.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, KeyCode, Model, Msg, KeyMsg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span>;\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        (<span class=\"hljs-keyword\">Self</span> {}, <span class=\"hljs-literal\">None</span>)\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-comment\">// Quit when &#x27;q&#x27; is pressed</span>\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(key_msg) = msg.downcast_ref::&lt;KeyMsg&gt;() {\n            <span class=\"hljs-keyword\">if</span> key_msg.key == KeyCode::<span class=\"hljs-title function_ invoke__\">Char</span>(<span class=\"hljs-string\">&#x27;q&#x27;</span>) {\n                <span class=\"hljs-keyword\">return</span> <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">quit</span>());\n            }\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-string\">&quot;Press &#x27;q&#x27; to quit&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n    }\n}",
  "name": "quit",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn quit() -> Cmd",
  "description": "Creates a command that quits the application.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span>;\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> {};\n        <span class=\"hljs-comment\">// Execute operations in order</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">sequence</span>(<span class=\"hljs-built_in\">vec!</span>[\n            command::<span class=\"hljs-title function_ invoke__\">enter_alt_screen</span>(),     <span class=\"hljs-comment\">// First, enter alt screen</span>\n            command::<span class=\"hljs-title function_ invoke__\">clear_screen</span>(),         <span class=\"hljs-comment\">// Then clear it</span>\n            command::<span class=\"hljs-title function_ invoke__\">hide_cursor</span>(),          <span class=\"hljs-comment\">// Finally hide the cursor</span>\n        ]);\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(cmd))\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-string\">&quot;Ready&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>()\n    }\n}",
  "name": "sequence",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn sequence(cmds: Vec<Cmd>) -> Cmd",
  "description": "Creates a command that executes a sequence of commands sequentially.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    app_name: <span class=\"hljs-type\">String</span>,\n    document_name: <span class=\"hljs-type\">Option</span>&lt;<span class=\"hljs-type\">String</span>&gt;,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> {\n            app_name: <span class=\"hljs-string\">&quot;My App&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>(),\n            document_name: <span class=\"hljs-literal\">None</span>,\n        };\n        <span class=\"hljs-comment\">// Set initial window title</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">set_window_title</span>(model.app_name.<span class=\"hljs-title function_ invoke__\">clone</span>());\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(cmd))\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-comment\">// In a real app, you&#x27;d check for document open messages</span>\n        <span class=\"hljs-comment\">// Update title when document changes</span>\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(doc_name) = &amp;<span class=\"hljs-keyword\">self</span>.document_name {\n            <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">title</span> = <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;{} - {}&quot;</span>, doc_name, <span class=\"hljs-keyword\">self</span>.app_name);\n            <span class=\"hljs-keyword\">return</span> <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">set_window_title</span>(title));\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-keyword\">match</span> &amp;<span class=\"hljs-keyword\">self</span>.document_name {\n            <span class=\"hljs-title function_ invoke__\">Some</span>(doc) =&gt; <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Editing: {}&quot;</span>, doc),\n            <span class=\"hljs-literal\">None</span> =&gt; <span class=\"hljs-string\">&quot;No document open&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>(),\n        }\n    }\n}",
  "name": "set_window_title",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn set_window_title(title: String) -> Cmd",
  "description": "Creates a command that sets the terminal window title.",
  "methods": []
 },
 {
  "name": "show_cursor",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn show_cursor() -> Cmd",
  "description": "Creates a command that shows the terminal cursor.",
  "methods": []
 },
 {
  "name": "suspend",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn suspend() -> Cmd",
  "description": "Creates a command that suspends the application.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg};\n<span class=\"hljs-keyword\">use</span> std::time::Duration;\n\n<span class=\"hljs-meta\">#[derive(Debug)]</span>\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">TickMsg</span>;\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    counter: <span class=\"hljs-type\">u32</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> { counter: <span class=\"hljs-number\">0</span> };\n        <span class=\"hljs-comment\">// Start a timer that fires after 1 second</span>\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cmd</span> = command::<span class=\"hljs-title function_ invoke__\">tick</span>(Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">1</span>), |_| {\n            <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(TickMsg) <span class=\"hljs-keyword\">as</span> Msg\n        });\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(cmd))\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> msg.downcast_ref::&lt;TickMsg&gt;().<span class=\"hljs-title function_ invoke__\">is_some</span>() {\n            <span class=\"hljs-keyword\">self</span>.counter += <span class=\"hljs-number\">1</span>;\n            <span class=\"hljs-comment\">// Re-arm the timer for another tick</span>\n            <span class=\"hljs-keyword\">return</span> <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">tick</span>(Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">1</span>), |_| {\n                <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(TickMsg) <span class=\"hljs-keyword\">as</span> Msg\n            }));\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Counter: {}&quot;</span>, <span class=\"hljs-keyword\">self</span>.counter)\n    }\n}",
  "name": "tick",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn tick<F>(duration: Duration, f: F) -> Cmd\nwhere\n    F: FnOnce(Duration) -> Msg + Send + 'static,",
  "description": "Creates a command that produces a single message after a delay.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{command, Model, Msg, WindowSizeMsg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">MyModel</span> {\n    width: <span class=\"hljs-type\">u16</span>,\n    height: <span class=\"hljs-type\">u16</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">MyModel</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt;) {\n        <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">model</span> = <span class=\"hljs-keyword\">Self</span> { width: <span class=\"hljs-number\">0</span>, height: <span class=\"hljs-number\">0</span> };\n        <span class=\"hljs-comment\">// Get initial window size</span>\n        (model, <span class=\"hljs-title function_ invoke__\">Some</span>(command::<span class=\"hljs-title function_ invoke__\">window_size</span>()))\n    }\n\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;command::Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(size_msg) = msg.downcast_ref::&lt;WindowSizeMsg&gt;() {\n            <span class=\"hljs-keyword\">self</span>.width = size_msg.width;\n            <span class=\"hljs-keyword\">self</span>.height = size_msg.height;\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Window size: {}x{}&quot;</span>, <span class=\"hljs-keyword\">self</span>.width, <span class=\"hljs-keyword\">self</span>.height)\n    }\n}",
  "name": "window_size",
  "module": "command",
  "kind": "fn",
  "signature": "pub fn window_size() -> Cmd",
  "description": "Creates a command that requests the current window size.",
  "methods": []
 },
 {
  "name": "Cmd",
  "module": "command",
  "kind": "type",
  "signature": "pub type Cmd = Pin<Box<dyn Future<Output = Option<Msg>> + Send>>;",
  "description": "A command represents an asynchronous operation that may produce a message.",
  "methods": []
 },
 {
  "name": "KeyCode",
  "module": "",
  "kind": "enum",
  "signature": "pub enum KeyCode {\n    Backspace,\n    Enter,\n    Left,\n    Right,\n    Up,\n    Down,\n    Home,\n    End,\n    PageUp,\n    PageDown,\n    Tab,\n    BackTab,\n    Delete,\n    Insert,\n    F(u8),\n    Char(char),\n    Null,\n    Esc,\n    CapsLock,\n    ScrollLock,\n    NumLock,\n    PrintScreen,\n    Pause,\n    Menu,\n    KeypadBegin,\n    Media(MediaKeyCode),\n    Modifier(ModifierKeyCode),\n}",
  "description": "Represents a key.",
  "methods": [
   [
    "pub fn is_function_key(&self, n: u8) -> bool",
    "Returns true if the key code is the given function key."
   ],
   [
    "pub fn is_char(&self, c: char) -> bool",
    "Returns true if the key code is the given character."
   ],
   [
    "pub fn as_char(&self) -> Option<char>",
    "Returns the character if the key code is a character key."
   ],
   [
    "pub fn is_media_key(&self, media: MediaKeyCode) -> bool",
    "Returns true if the key code is the given media key."
   ],
   [
    "pub fn is_modifier(&self, modifier: ModifierKeyCode) -> bool",
    "Returns true if the key code is the given modifier key."
   ]
  ]
 },
 {
  "name": "MouseButton",
  "module": "",
  "kind": "enum",
  "signature": "pub enum MouseButton {\n    Left,\n    Right,\n    Middle,\n}",
  "description": "Represents a mouse button.",
  "methods": []
 },
 {
  "name": "MouseEventKind",
  "module": "",
  "kind": "enum",
  "signature": "pub enum MouseEventKind {\n    Down(MouseButton),\n    Up(MouseButton),\n    Drag(MouseButton),\n    Moved,\n    ScrollDown,\n    ScrollUp,\n    ScrollLeft,\n    ScrollRight,\n}",
  "description": "A mouse event kind.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::Error;\n\n<span class=\"hljs-comment\">// Create a configuration error</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">err</span> = Error::<span class=\"hljs-title function_ invoke__\">Configuration</span>(<span class=\"hljs-string\">&quot;Invalid input device&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>());\n\n<span class=\"hljs-comment\">// Create a program panic error</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">panic_err</span> = Error::<span class=\"hljs-title function_ invoke__\">ProgramPanic</span>(<span class=\"hljs-string\">&quot;Model update failed&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>());",
  "name": "Error",
  "module": "error",
  "kind": "enum",
  "signature": "pub enum Error {\n    ProgramPanic(String),\n    ProgramKilled,\n    Interrupted,\n    Io(Error),\n    Terminal(String),\n    ChannelSend,\n    ChannelReceive,\n    Configuration(String),\n    CommandExecution(String),\n    SendError,\n    ChannelFull,\n    ChannelClosed,\n}",
  "description": "The main error type for bubbletea-rs operations.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::{EventReceiver, EventSender, Msg};\n<span class=\"hljs-keyword\">use</span> tokio::sync::mpsc;\n\n<span class=\"hljs-keyword\">async</span> <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">example</span>() {\n    <span class=\"hljs-keyword\">let</span> (tx, rx) = mpsc::unbounded_channel::&lt;Msg&gt;();\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-keyword\">mut </span><span class=\"hljs-variable\">receiver</span> = EventReceiver::<span class=\"hljs-title function_ invoke__\">Unbounded</span>(rx);\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">sender</span> = EventSender::<span class=\"hljs-title function_ invoke__\">from_unbounded</span>(tx);\n\n<span class=\"hljs-comment\">// Send and receive a message</span>\nsender.<span class=\"hljs-title function_ invoke__\">send</span>(<span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-number\">42</span>)).<span class=\"hljs-title function_ invoke__\">unwrap</span>();\n    <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(msg) = receiver.<span class=\"hljs-title function_ invoke__\">recv</span>().<span class=\"hljs-keyword\">await</span> {\n        <span class=\"hljs-comment\">// Process the message</span>\n    }\n}",
  "name": "EventReceiver",
  "module": "event",
  "kind": "enum",
  "signature": "pub enum EventReceiver {\n    Unbounded(UnboundedReceiver<Msg>),\n    Bounded(Receiver<Msg>),\n}",
  "description": "Event receiver abstraction that can be either bounded or unbounded.",
  "methods": [
   [
    "pub async fn recv(&mut self) -> Option<Msg>",
    "Receive the next message from the channel."
   ]
  ]
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::{EventSender, Msg};\n<span class=\"hljs-keyword\">use</span> tokio::sync::mpsc;\n\n<span class=\"hljs-comment\">// Create from unbounded channel</span>\n<span class=\"hljs-keyword\">let</span> (tx, _rx) = mpsc::unbounded_channel::&lt;Msg&gt;();\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">sender</span> = EventSender::<span class=\"hljs-title function_ invoke__\">from_unbounded</span>(tx);\n\n<span class=\"hljs-comment\">// Send a message</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">msg</span>: Msg = <span class=\"hljs-type\">Box</span>::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-string\">&quot;Hello&quot;</span>);\nsender.<span class=\"hljs-title function_ invoke__\">send</span>(msg).<span class=\"hljs-title function_ invoke__\">unwrap</span>();",
  "name": "EventSender",
  "module": "event",
  "kind": "enum",
  "signature": "pub enum EventSender {\n    Unbounded(UnboundedSender<Msg>),\n    Bounded(Sender<Msg>),\n}",
  "description": "Event sender abstraction that can be either bounded or unbounded.",
  "methods": [
   [
    "pub fn send(&self, msg: Msg) -> Result<(), Error>",
    "Send a message through the channel."
   ],
   [
    "pub fn is_closed(&self) -> bool",
    "Check if the sender is closed."
   ],
   [
    "pub fn from_unbounded(tx: UnboundedSender<Msg>) -> Self",
    "Create an EventSender from an UnboundedSender (for backward compatibility)."
   ],
   [
    "pub fn from_bounded(tx: Sender<Msg>) -> Self",
    "Create an EventSender from a bounded Sender (for testing)."
   ]
  ]
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::next_timer_id;\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">id1</span> = <span class=\"hljs-title function_ invoke__\">next_timer_id</span>();\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">id2</span> = <span class=\"hljs-title function_ invoke__\">next_timer_id</span>();\n<span class=\"hljs-built_in\">assert_ne!</span>(id1, id2);",
  "name": "next_timer_id",
  "module": "event",
  "kind": "fn",
  "signature": "pub fn next_timer_id() -> u64",
  "description": "Generates a unique timer ID.",
  "methods": []
 },
 {
  "name": "BlurMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct BlurMsg;",
  "description": "A message indicating that the terminal lost focus.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::CancelAllTimersMsg;\n\n<span class=\"hljs-comment\">// Cancel all timers</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cancel_all</span> = CancelAllTimersMsg;",
  "name": "CancelAllTimersMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct CancelAllTimersMsg;",
  "description": "A message to cancel all active timers.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::{CancelTimerMsg, next_timer_id};\n\n<span class=\"hljs-comment\">// Cancel a specific timer</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">timer_id</span> = <span class=\"hljs-title function_ invoke__\">next_timer_id</span>();\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">cancel_msg</span> = CancelTimerMsg { timer_id };",
  "name": "CancelTimerMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct CancelTimerMsg {\n    pub timer_id: u64,\n}",
  "description": "A message to cancel a specific timer.",
  "methods": []
 },
 {
  "name": "CancellationToken",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct CancellationToken { /* private fields */ }",
  "description": "A lightweight cancellation token for signalling graceful shutdown.",
  "methods": [
   [
    "pub fn new() -> Self",
    "Creates a new, uncancelled token."
   ],
   [
    "pub fn cancel(&self)",
    "Marks the token as cancelled and wakes all pending cancelled waiters."
   ],
   [
    "pub fn is_cancelled(&self) -> bool",
    "Returns true if cancel has been called."
   ],
   [
    "pub async fn cancelled(&self)",
    "Waits until cancel is called. Resolves immediately if already cancelled."
   ]
  ]
 },
 {
  "name": "ClearScreenMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct ClearScreenMsg;",
  "description": "A message to signal the terminal to clear the screen.",
  "methods": []
 },
 {
  "name": "DisableBracketedPasteMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct DisableBracketedPasteMsg;",
  "description": "A message to signal the terminal to disable bracketed paste mode.",
  "methods": []
 },
 {
  "name": "DisableMouseMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct DisableMouseMsg;",
  "description": "A message to signal the terminal to disable mouse reporting.",
  "methods": []
 },
 {
  "name": "DisableReportFocusMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct DisableReportFocusMsg;",
  "description": "A message to signal the terminal to disable focus reporting.",
  "methods": []
 },
 {
  "name": "EnableBracketedPasteMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct EnableBracketedPasteMsg;",
  "description": "A message to signal the terminal to enable bracketed paste mode.",
  "methods": []
 },
 {
  "name": "EnableMouseAllMotionMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct EnableMouseAllMotionMsg;",
  "description": "A message to signal the terminal to enable all mouse motion reporting.",
  "methods": []
 },
 {
  "name": "EnableMouseCellMotionMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct EnableMouseCellMotionMsg;",
  "description": "A message to signal the terminal to enable mouse cell motion reporting.",
  "methods": []
 },
 {
  "name": "EnableReportFocusMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct EnableReportFocusMsg;",
  "description": "A message to signal the terminal to enable focus reporting.",
  "methods": []
 },
 {
  "name": "EnterAltScreenMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct EnterAltScreenMsg;",
  "description": "A message to signal the terminal to enter the alternate screen buffer.",
  "methods": []
 },
 {
  "name": "ExitAltScreenMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct ExitAltScreenMsg;",
  "description": "A message to signal the terminal to exit the alternate screen buffer.",
  "methods": []
 },
 {
  "name": "FocusMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct FocusMsg;",
  "description": "A message indicating that the terminal gained focus.",
  "methods": []
 },
 {
  "name": "HideCursorMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct HideCursorMsg;",
  "description": "A message to signal the terminal to hide the cursor.",
  "methods": []
 },
 {
  "name": "InterruptMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct InterruptMsg;",
  "description": "A message to signal an application interruption.",
  "methods": []
 },
 {
  "name": "KeyMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct KeyMsg {\n    pub key: KeyCode,\n    pub modifiers: KeyModifiers,\n}",
  "description": "A message indicating a keyboard input event.",
  "methods": [
   [
    "pub fn is_char(&self, c: char) -> bool",
    "Returns true if this event matches the plain character c (without Ctrl or Alt)."
   ],
   [
    "pub fn is_ctrl(&self, c: char) -> bool",
    "Returns true if this event is Ctrl+<c> (case-insensitive for ASCII letters)."
   ],
   [
    "pub fn is_alt(&self, c: char) -> bool",
    "Returns true if this event is Alt+<c> (case-insensitive for ASCII letters)."
   ],
   [
    "pub fn is_enter(&self) -> bool",
    "Returns true if the Enter key was pressed."
   ],
   [
    "pub fn is_esc(&self) -> bool",
    "Returns true if the Esc key was pressed."
   ],
   [
    "pub fn has_ctrl(&self) -> bool",
    "Returns true if the Control modifier is active."
   ],
   [
    "pub fn has_alt(&self) -> bool",
    "Returns true if the Alt modifier is active."
   ],
   [
    "pub fn has_shift(&self) -> bool",
    "Returns true if the Shift modifier is active."
   ]
  ]
 },
 {
  "name": "KillMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct KillMsg;",
  "description": "A message to forcefully kill the application immediately.",
  "methods": []
 },
 {
  "name": "MouseMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct MouseMsg {\n    pub x: u16,\n    pub y: u16,\n    pub button: MouseEventKind,\n    pub modifiers: KeyModifiers,\n}",
  "description": "A message indicating a mouse input event.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::PasteMsg;\n\n<span class=\"hljs-comment\">// Handling a paste event in your model&#x27;s update method</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">paste_msg</span> = <span class=\"hljs-title function_ invoke__\">PasteMsg</span>(<span class=\"hljs-string\">&quot;Hello\\nWorld&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>());\n<span class=\"hljs-comment\">// The text contains the exact pasted content</span>\n<span class=\"hljs-built_in\">assert_eq!</span>(paste_msg.<span class=\"hljs-number\">0</span>, <span class=\"hljs-string\">&quot;Hello\\nWorld&quot;</span>);",
  "name": "PasteMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct PasteMsg(pub String);",
  "description": "A message indicating that text was pasted into the terminal (bracketed paste).",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::PrintMsg;\n\n<span class=\"hljs-comment\">// Print a simple message</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">msg</span> = <span class=\"hljs-title function_ invoke__\">PrintMsg</span>(<span class=\"hljs-string\">&quot;Hello, Terminal!&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>());",
  "name": "PrintMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct PrintMsg(pub String);",
  "description": "A message to print a line to the terminal.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::PrintfMsg;\n\n<span class=\"hljs-comment\">// Print formatted text without automatic newline</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">msg</span> = <span class=\"hljs-title function_ invoke__\">PrintfMsg</span>(<span class=\"hljs-string\">&quot;Progress: 50%\\r&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>());",
  "name": "PrintfMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct PrintfMsg(pub String);",
  "description": "A message to print formatted text to the terminal.",
  "methods": []
 },
 {
  "name": "QuitMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct QuitMsg;",
  "description": "A message to signal the application to quit.",
  "methods": []
 },
 {
  "name": "RequestWindowSizeMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct RequestWindowSizeMsg;",
  "description": "A message to signal the terminal to request its current window size.",
  "methods": []
 },
 {
  "name": "ResumeMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct ResumeMsg;",
  "description": "A message to signal the application to resume after suspension.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::event::SetWindowTitleMsg;\n\n<span class=\"hljs-comment\">// Set a custom window title</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">msg</span> = <span class=\"hljs-title function_ invoke__\">SetWindowTitleMsg</span>(<span class=\"hljs-string\">&quot;My App - Document.txt&quot;</span>.<span class=\"hljs-title function_ invoke__\">to_string</span>());",
  "name": "SetWindowTitleMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct SetWindowTitleMsg(pub String);",
  "description": "A message to set the terminal window title.",
  "methods": []
 },
 {
  "name": "ShowCursorMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct ShowCursorMsg;",
  "description": "A message to signal the terminal to show the cursor.",
  "methods": []
 },
 {
  "name": "SuspendMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct SuspendMsg;",
  "description": "A message to signal the application to suspend.",
  "methods": []
 },
 {
  "name": "WindowSizeMsg",
  "module": "event",
  "kind": "struct",
  "signature": "pub struct WindowSizeMsg {\n    pub width: u16,\n    pub height: u16,\n}",
  "description": "A message indicating a change in the terminal window size.",
  "methods": []
 },
 {
  "name": "Msg",
  "module": "event",
  "kind": "type",
  "signature": "pub type Msg = Box<dyn Any + Send>;",
  "description": "A message represents any event that can trigger a model update.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::gradient::charm_default_gradient;\n\n<span class=\"hljs-keyword\">let</span> (start, end) = <span class=\"hljs-title function_ invoke__\">charm_default_gradient</span>();\n<span class=\"hljs-built_in\">assert_eq!</span>(start, (<span class=\"hljs-number\">0xFF</span>, <span class=\"hljs-number\">0x7C</span>, <span class=\"hljs-number\">0xCB</span>)); <span class=\"hljs-comment\">// #FF7CCB</span>\n<span class=\"hljs-built_in\">assert_eq!</span>(end, (<span class=\"hljs-number\">0xFD</span>, <span class=\"hljs-number\">0xFF</span>, <span class=\"hljs-number\">0x8C</span>));   <span class=\"hljs-comment\">// #FDFF8C</span>\n\n<span class=\"hljs-built_in\">println!</span>(<span class=\"hljs-string\">&quot;Start: RGB({}, {}, {})&quot;</span>, start.<span class=\"hljs-number\">0</span>, start.<span class=\"hljs-number\">1</span>, start.<span class=\"hljs-number\">2</span>);\n<span class=\"hljs-built_in\">println!</span>(<span class=\"hljs-string\">&quot;End: RGB({}, {}, {})&quot;</span>, end.<span class=\"hljs-number\">0</span>, end.<span class=\"hljs-number\">1</span>, end.<span class=\"hljs-number\">2</span>);",
  "name": "charm_default_gradient",
  "module": "gradient",
  "kind": "fn",
  "signature": "pub fn charm_default_gradient() -> ((u8, u8, u8), (u8, u8, u8))",
  "description": "Returns the default gradient color endpoints used by Charm’s Bubble Tea framework.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::gradient::gradient_filled_segment;\n\n<span class=\"hljs-comment\">// Create a 10-character gradient progress bar</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">progress</span> = <span class=\"hljs-title function_ invoke__\">gradient_filled_segment</span>(<span class=\"hljs-number\">10</span>, <span class=\"hljs-string\">&#x27;█&#x27;</span>);\n<span class=\"hljs-built_in\">println!</span>(<span class=\"hljs-string\">&quot;{}&quot;</span>, progress);\n\n<span class=\"hljs-comment\">// Create a loading spinner segment</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">spinner</span> = <span class=\"hljs-title function_ invoke__\">gradient_filled_segment</span>(<span class=\"hljs-number\">5</span>, <span class=\"hljs-string\">&#x27;▓&#x27;</span>);\n<span class=\"hljs-built_in\">print!</span>(<span class=\"hljs-string\">&quot;Loading: {}\\r&quot;</span>, spinner);\n\n<span class=\"hljs-comment\">// Empty width returns empty string</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">empty</span> = <span class=\"hljs-title function_ invoke__\">gradient_filled_segment</span>(<span class=\"hljs-number\">0</span>, <span class=\"hljs-string\">&#x27;█&#x27;</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(empty, <span class=\"hljs-string\">&quot;&quot;</span>);",
  "name": "gradient_filled_segment",
  "module": "gradient",
  "kind": "fn",
  "signature": "pub fn gradient_filled_segment(filled_width: usize, ch: char) -> String",
  "description": "Creates a gradient-colored text segment for terminal display.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::gradient::gradient_filled_segment_with_buffer;\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-keyword\">mut </span><span class=\"hljs-variable\">buffer</span> = <span class=\"hljs-type\">String</span>::<span class=\"hljs-title function_ invoke__\">new</span>();\n\n<span class=\"hljs-comment\">// Simulate an animated progress bar</span>\n<span class=\"hljs-keyword\">for</span> <span class=\"hljs-variable\">progress</span> <span class=\"hljs-keyword\">in</span> <span class=\"hljs-number\">0</span>..=<span class=\"hljs-number\">10</span> {\n    <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">segment</span> = <span class=\"hljs-title function_ invoke__\">gradient_filled_segment_with_buffer</span>(progress, <span class=\"hljs-string\">&#x27;█&#x27;</span>, &amp;<span class=\"hljs-keyword\">mut</span> buffer);\n    <span class=\"hljs-built_in\">println!</span>(<span class=\"hljs-string\">&quot;Progress: [{}{}]&quot;</span>, segment, <span class=\"hljs-string\">&quot; &quot;</span>.<span class=\"hljs-title function_ invoke__\">repeat</span>(<span class=\"hljs-number\">10</span> - progress));\n    <span class=\"hljs-comment\">// Buffer is automatically reused for the next iteration</span>\n}\n\n<span class=\"hljs-comment\">// The buffer retains its capacity for future use</span>\n<span class=\"hljs-built_in\">assert!</span>(buffer.<span class=\"hljs-title function_ invoke__\">capacity</span>() &gt;= <span class=\"hljs-number\">250</span>); <span class=\"hljs-comment\">// Approximate capacity after 10 characters</span>",
  "name": "gradient_filled_segment_with_buffer",
  "module": "gradient",
  "kind": "fn",
  "signature": "pub fn gradient_filled_segment_with_buffer(\n    filled_width: usize,\n    ch: char,\n    buffer: &mut String,\n) -> &str",
  "description": "Creates a gradient-colored text segment using a reusable buffer for optimal performance.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::gradient::lerp_rgb;\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">red</span> = (<span class=\"hljs-number\">255</span>, <span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">0</span>);\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">blue</span> = (<span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">255</span>);\n\n<span class=\"hljs-comment\">// Get the starting color</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">start</span> = <span class=\"hljs-title function_ invoke__\">lerp_rgb</span>(red, blue, <span class=\"hljs-number\">0.0</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(start, (<span class=\"hljs-number\">255</span>, <span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">0</span>));\n\n<span class=\"hljs-comment\">// Get the ending color  </span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">end</span> = <span class=\"hljs-title function_ invoke__\">lerp_rgb</span>(red, blue, <span class=\"hljs-number\">1.0</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(end, (<span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">255</span>));\n\n<span class=\"hljs-comment\">// Get a color halfway between red and blue (purple)</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">middle</span> = <span class=\"hljs-title function_ invoke__\">lerp_rgb</span>(red, blue, <span class=\"hljs-number\">0.5</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(middle, (<span class=\"hljs-number\">128</span>, <span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">128</span>));\n\n<span class=\"hljs-comment\">// Values outside [0,1] are clamped</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">clamped</span> = <span class=\"hljs-title function_ invoke__\">lerp_rgb</span>(red, blue, <span class=\"hljs-number\">2.0</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(clamped, (<span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">0</span>, <span class=\"hljs-number\">255</span>)); <span class=\"hljs-comment\">// Same as t=1.0</span>",
  "name": "lerp_rgb",
  "module": "gradient",
  "kind": "fn",
  "signature": "pub fn lerp_rgb(start: (u8, u8, u8), end: (u8, u8, u8), t: f64) -> (u8, u8, u8)",
  "description": "Performs linear interpolation between two RGB colors.",
  "methods": []
 },
 {
  "name": "InputSource",
  "module": "input",
  "kind": "enum",
  "signature": "pub enum InputSource {\n    Terminal,\n    Custom(Pin<Box<dyn AsyncRead + Send + Unpin>>),\n}",
  "description": "Represents different input sources that the InputHandler can read from.",
  "methods": []
 },
 {
  "name": "InputHandler",
  "module": "input",
  "kind": "struct",
  "signature": "pub struct InputHandler {\n    pub event_tx: EventSender,\n    pub input_source: InputSource,\n}",
  "description": "InputHandler is responsible for processing terminal events and sending them as messages to the Program’s event loop.",
  "methods": [
   [
    "pub fn new<T>(event_tx: T) -> Self\nwhere\n    T: Into<EventSender>,",
    "Creates a new InputHandler with the given message sender using terminal input."
   ],
   [
    "pub fn with_source<T>(event_tx: T, input_source: InputSource) -> Self\nwhere\n    T: Into<EventSender>,",
    "Creates a new InputHandler with a custom input source."
   ],
   [
    "pub async fn run(self) -> Result<(), Error>",
    "Runs the input handler loop asynchronously."
   ]
  ]
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::logging::log_to_file;\n<span class=\"hljs-keyword\">use</span> std::path::PathBuf;\n\n<span class=\"hljs-comment\">// Using a string path</span>\n<span class=\"hljs-title function_ invoke__\">log_to_file</span>(<span class=\"hljs-string\">&quot;application.log&quot;</span>, <span class=\"hljs-string\">&quot;MyApp&quot;</span>)?;\n\n<span class=\"hljs-comment\">// Using a PathBuf</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">log_path</span> = PathBuf::<span class=\"hljs-title function_ invoke__\">from</span>(<span class=\"hljs-string\">&quot;logs&quot;</span>).<span class=\"hljs-title function_ invoke__\">join</span>(<span class=\"hljs-string\">&quot;app.log&quot;</span>);\n<span class=\"hljs-title function_ invoke__\">log_to_file</span>(log_path, <span class=\"hljs-string\">&quot;MyApp&quot;</span>)?;\n\n<span class=\"hljs-comment\">// Using a relative path</span>\n<span class=\"hljs-title function_ invoke__\">log_to_file</span>(<span class=\"hljs-string\">&quot;./logs/debug.log&quot;</span>, <span class=\"hljs-string\">&quot;Debug&quot;</span>)?;",
  "name": "log_to_file",
  "module": "logging",
  "kind": "fn",
  "signature": "pub fn log_to_file(path: impl AsRef<Path>, prefix: &str) -> Result<(), Error>",
  "description": "Set up file logging for the application.",
  "methods": []
 },
 {
  "name": "MemoryHealth",
  "module": "memory",
  "kind": "struct",
  "signature": "pub struct MemoryHealth {\n    pub is_healthy: bool,\n    pub issues: Vec<String>,\n    pub snapshot: MemorySnapshot,\n}",
  "description": "Health check result for memory usage.",
  "methods": []
 },
 {
  "name": "MemoryMonitor",
  "module": "memory",
  "kind": "struct",
  "signature": "pub struct MemoryMonitor {\n    pub active_timers: Arc<AtomicU64>,\n    pub active_tasks: Arc<AtomicU64>,\n    pub channel_depth: Arc<AtomicU64>,\n    pub messages_processed: Arc<AtomicU64>,\n    pub peak_memory_bytes: Arc<AtomicU64>,\n}",
  "description": "Memory usage statistics and monitoring.",
  "methods": [
   [
    "pub fn new() -> Self",
    "Create a new memory monitor."
   ],
   [
    "pub fn timer_added(&self)",
    "Increment the timer count."
   ],
   [
    "pub fn timer_removed(&self)",
    "Decrement the timer count."
   ],
   [
    "pub fn get_active_timers(&self) -> u64",
    "Get the current number of active timers."
   ],
   [
    "pub fn task_spawned(&self)",
    "Increment the task count."
   ],
   [
    "pub fn task_completed(&self)",
    "Decrement the task count."
   ],
   [
    "pub fn get_active_tasks(&self) -> u64",
    "Get the current number of active tasks."
   ],
   [
    "pub fn set_channel_depth(&self, depth: u64)",
    "Update the channel depth."
   ],
   [
    "pub fn get_channel_depth(&self) -> u64",
    "Get the current channel depth."
   ],
   [
    "pub fn message_processed(&self)",
    "Increment the message count."
   ],
   [
    "pub fn get_messages_processed(&self) -> u64",
    "Get the total number of messages processed."
   ],
   [
    "pub fn update_peak_memory(&self, bytes: u64)",
    "Update peak memory usage (if tracking is enabled)."
   ],
   [
    "pub fn get_peak_memory_bytes(&self) -> u64",
    "Get the peak memory usage."
   ],
   [
    "pub fn snapshot(&self) -> MemorySnapshot",
    "Get a snapshot of all current metrics."
   ],
   [
    "pub fn reset(&self)",
    "Reset all counters to zero."
   ],
   [
    "pub fn check_health(&self) -> MemoryHealth",
    "Check if any metrics indicate potential memory issues."
   ]
  ]
 },
 {
  "name": "MemorySnapshot",
  "module": "memory",
  "kind": "struct",
  "signature": "pub struct MemorySnapshot {\n    pub active_timers: u64,\n    pub active_tasks: u64,\n    pub channel_depth: u64,\n    pub messages_processed: u64,\n    pub peak_memory_bytes: u64,\n}",
  "description": "A snapshot of memory usage metrics at a point in time.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::{Model, Msg, Cmd, KeyMsg};\n\n<span class=\"hljs-keyword\">struct</span> <span class=\"hljs-title class_\">Counter</span> {\n    value: <span class=\"hljs-type\">i32</span>,\n}\n\n<span class=\"hljs-keyword\">impl</span> <span class=\"hljs-title class_\">Model</span> <span class=\"hljs-keyword\">for</span> <span class=\"hljs-title class_\">Counter</span> {\n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">init</span>() <span class=\"hljs-punctuation\">-&gt;</span> (<span class=\"hljs-keyword\">Self</span>, <span class=\"hljs-type\">Option</span>&lt;Cmd&gt;) {\n        (<span class=\"hljs-keyword\">Self</span> { value: <span class=\"hljs-number\">0</span> }, <span class=\"hljs-literal\">None</span>)\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">update</span>(&amp;<span class=\"hljs-keyword\">mut</span> <span class=\"hljs-keyword\">self</span>, msg: Msg) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">Option</span>&lt;Cmd&gt; {\n        <span class=\"hljs-keyword\">if</span> <span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">Some</span>(key_msg) = msg.downcast_ref::&lt;KeyMsg&gt;() {\n            <span class=\"hljs-keyword\">match</span> key_msg.key {\n                bubbletea_rs::KeyCode::Up =&gt; <span class=\"hljs-keyword\">self</span>.value += <span class=\"hljs-number\">1</span>,\n                bubbletea_rs::KeyCode::Down =&gt; <span class=\"hljs-keyword\">self</span>.value -= <span class=\"hljs-number\">1</span>,\n                _ =&gt; {}\n            }\n        }\n        <span class=\"hljs-literal\">None</span>\n    }\n     \n    <span class=\"hljs-keyword\">fn</span> <span class=\"hljs-title function_\">view</span>(&amp;<span class=\"hljs-keyword\">self</span>) <span class=\"hljs-punctuation\">-&gt;</span> <span class=\"hljs-type\">String</span> {\n        <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;Counter: {} (↑/↓ to change)&quot;</span>, <span class=\"hljs-keyword\">self</span>.value)\n    }\n}",
  "name": "Model",
  "module": "model",
  "kind": "trait",
  "signature": "pub trait Model:\n    Send\n    + Sized\n    + 'static {\n    // Required methods\n    fn init() -> (Self, Option<Cmd>);\n    fn update(&mut self, msg: Msg) -> Option<Cmd>;\n    fn view(&self) -> String;\n}",
  "description": "The Model trait defines the core interface for bubbletea-rs applications.",
  "methods": [
   [
    "fn init() -> (Self, Option<Cmd>)",
    "Initialize the model with its initial state and optional startup command."
   ],
   [
    "fn update(&mut self, msg: Msg) -> Option<Cmd>",
    "Update the model in response to a received message."
   ],
   [
    "fn view(&self) -> String",
    "Render the current model state as a string for terminal display."
   ]
  ]
 },
 {
  "name": "MouseMotion",
  "module": "program",
  "kind": "enum",
  "signature": "pub enum MouseMotion {\n    None,\n    Cell,\n    All,\n}",
  "description": "Defines the different modes for mouse motion reporting.",
  "methods": []
 },
 {
  "name": "Program",
  "module": "program",
  "kind": "struct",
  "signature": "pub struct Program<M: Model> {\n    pub config: ProgramConfig,\n    /* private fields */\n}",
  "description": "The main Program struct that coordinates the application.",
  "methods": [
   [
    "pub fn builder() -> ProgramBuilder<M>",
    "Creates a new ProgramBuilder for configuring and building a Program."
   ],
   [
    "pub fn with_model(model: M) -> ProgramBuilder<M>",
    "Creates a new ProgramBuilder pre-configured with an initial model instance."
   ],
   [
    "pub async fn run(self) -> Result<M, Error>",
    "Runs the bubbletea-rs application."
   ],
   [
    "pub fn handle(&self) -> ProgramHandle",
    "Returns a clonable ProgramHandle for sending messages, quitting, killing, or waiting for the program after Program::run starts."
   ],
   [
    "pub fn send_msg<T: Any + Send + 'static>(&self, msg: T) -> Result<(), Error>",
    "Sends any typed message to the Program’s event loop."
   ],
   [
    "pub fn sender(&self) -> EventSender",
    "Returns a sender that can be used to send messages to the Program’s event loop."
   ],
   [
    "pub fn send(&self, msg: Msg) -> Result<(), Error>",
    "Sends a message to the Program’s event loop."
   ],
   [
    "pub fn quit(&self)",
    "Sends a QuitMsg to the Program’s event loop, initiating a graceful shutdown."
   ],
   [
    "pub fn memory_monitor(&self) -> Option<&MemoryMonitor>",
    "Get a reference to the memory monitor, if enabled."
   ],
   [
    "pub fn memory_health(&self) -> Option<MemoryHealth>",
    "Get memory usage health information, if monitoring is enabled."
   ],
   [
    "pub fn kill(&self)",
    "Sends a KillMsg to the Program’s event loop, initiating an immediate termination."
   ],
   [
    "pub async fn wait(&self)",
    "Waits for the Program to finish execution."
   ],
   [
    "pub async fn release_terminal(&mut self) -> Result<(), Error>",
    "Releases control of the terminal."
   ],
   [
    "pub async fn restore_terminal(&mut self) -> Result<(), Error>",
    "Restores control of the terminal."
   ],
   [
    "pub async fn println(&mut self, s: String) -> Result<(), Error>",
    "Prints a line to the terminal without going through the renderer."
   ],
   [
    "pub async fn printf(&mut self, s: String) -> Result<(), Error>",
    "Prints formatted text to the terminal without going through the renderer."
   ]
  ]
 },
 {
  "name": "ProgramBuilder",
  "module": "program",
  "kind": "struct",
  "signature": "pub struct ProgramBuilder<M: Model> { /* private fields */ }",
  "description": "A builder for creating and configuring Program instances.",
  "methods": [
   [
    "pub fn with_model(self, model: M) -> Self",
    "Uses a pre-constructed model instance instead of calling Model::init."
   ],
   [
    "pub fn with_model_and_cmd(self, model: M, init_cmd: Option<Cmd>) -> Self",
    "Uses a pre-constructed model instance and optional startup command instead of calling Model::init."
   ],
   [
    "pub fn with_environment(self, env: HashMap<String, String>) -> Self",
    "Sets environment variables to apply to external process commands created via command::exec_process."
   ],
   [
    "pub fn alt_screen(self, enabled: bool) -> Self",
    "Sets whether to use the alternate screen buffer."
   ],
   [
    "pub fn mouse_motion(self, motion: MouseMotion) -> Self",
    "Sets the mouse motion reporting mode."
   ],
   [
    "pub fn report_focus(self, enabled: bool) -> Self",
    "Sets whether to report focus events."
   ],
   [
    "pub fn with_fps(self, fps: u32) -> Self",
    "Sets the target frames per second for rendering."
   ],
   [
    "pub fn without_renderer(self) -> Self",
    "Disables the renderer."
   ],
   [
    "pub fn catch_panics(self, enabled: bool) -> Self",
    "Sets whether to catch panics."
   ],
   [
    "pub fn signal_handler(self, enabled: bool) -> Self",
    "Sets whether to enable signal handling."
   ],
   [
    "pub fn bracketed_paste(self, enabled: bool) -> Self",
    "Sets whether to enable bracketed paste mode."
   ],
   [
    "pub fn input_tty(self) -> Self",
    "Configures the program to use the default terminal input (stdin)."
   ],
   [
    "pub fn input(self, reader: impl AsyncRead + Send + Unpin + 'static) -> Self",
    "Sets a custom input reader for the program."
   ],
   [
    "pub fn output(self, writer: impl AsyncWrite + Send + Unpin + 'static) -> Self",
    "Sets a custom output writer for the program."
   ],
   [
    "pub fn context(self, token: CancellationToken) -> Self",
    "Sets an external cancellation token for the program."
   ],
   [
    "pub fn filter(self, f: impl Fn(&M, Msg) -> Option<Msg> + Send + 'static) -> Self",
    "Sets a model-aware message filter function."
   ],
   [
    "pub fn event_channel_buffer(self, buffer_size: Option<usize>) -> Self",
    "Sets the event channel buffer size."
   ],
   [
    "pub fn memory_monitoring(self, enabled: bool) -> Self",
    "Enables memory usage monitoring."
   ],
   [
    "pub fn build(self) -> Result<Program<M>, Error>",
    "Builds the Program instance with the configured options."
   ]
  ]
 },
 {
  "name": "ProgramConfig",
  "module": "program",
  "kind": "struct",
  "signature": "pub struct ProgramConfig {\n    pub alt_screen: bool,\n    pub mouse_motion: MouseMotion,\n    pub report_focus: bool,\n    pub fps: u32,\n    pub without_renderer: bool,\n    pub catch_panics: bool,\n    pub signal_handler: bool,\n    pub bracketed_paste: bool,\n    pub output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,\n    pub cancellation_token: Option<CancellationToken>,\n    pub input_source: Option<InputSource>,\n    pub event_channel_buffer: Option<usize>,\n    pub memory_monitoring: bool,\n    pub environment: Option<HashMap<String, String>>,\n}",
  "description": "Configuration options for a Program.",
  "methods": []
 },
 {
  "name": "ProgramHandle",
  "module": "program",
  "kind": "struct",
  "signature": "pub struct ProgramHandle { /* private fields */ }",
  "description": "A clonable handle for controlling and observing a running Program.",
  "methods": [
   [
    "pub fn send(&self, msg: Msg) -> Result<(), Error>",
    "Sends a raw Msg to the program’s event loop."
   ],
   [
    "pub fn send_msg<T: Any + Send + 'static>(&self, msg: T) -> Result<(), Error>",
    "Sends any typed message to the program’s event loop."
   ],
   [
    "pub fn quit(&self)",
    "Requests a graceful shutdown, falling back to an out-of-band signal if the bounded event channel is full."
   ],
   [
    "pub fn kill(&self)",
    "Requests immediate termination via an out-of-band token so it cannot be dropped when the bounded event channel is full."
   ],
   [
    "pub fn is_finished(&self) -> bool",
    "Returns true once Program::run has exited."
   ],
   [
    "pub async fn wait(&self)",
    "Waits asynchronously until Program::run has exited."
   ]
  ]
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::progress::bar;\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">percent</span> = <span class=\"hljs-number\">0.5</span>;\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-variable\">line</span> = <span class=\"hljs-built_in\">format!</span>(<span class=\"hljs-string\">&quot;{} {:&gt;3.0}%&quot;</span>, <span class=\"hljs-title function_ invoke__\">bar</span>(<span class=\"hljs-number\">40</span>, percent), percent * <span class=\"hljs-number\">100.0</span>);\n<span class=\"hljs-built_in\">assert!</span>(line.<span class=\"hljs-title function_ invoke__\">ends_with</span>(<span class=\"hljs-string\">&quot;░  50%&quot;</span>));",
  "name": "bar",
  "module": "progress",
  "kind": "fn",
  "signature": "pub fn bar(width: usize, percent: f64) -> String",
  "description": "Renders a bar exactly width columns wide, using Charm’s default gradient for the filled part and ░ for the rest.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::progress::format_bytes;\n\n<span class=\"hljs-built_in\">assert_eq!</span>(<span class=\"hljs-title function_ invoke__\">format_bytes</span>(<span class=\"hljs-number\">512</span>), <span class=\"hljs-string\">&quot;512 B&quot;</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(<span class=\"hljs-title function_ invoke__\">format_bytes</span>(<span class=\"hljs-number\">1_572_864</span>), <span class=\"hljs-string\">&quot;1.50 MiB&quot;</span>);",
  "name": "format_bytes",
  "module": "progress",
  "kind": "fn",
  "signature": "pub fn format_bytes(bytes: u64) -> String",
  "description": "Formats a byte count with binary units: 512 B, 1.50 MiB.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::progress::format_duration;\n<span class=\"hljs-keyword\">use</span> std::time::Duration;\n\n<span class=\"hljs-built_in\">assert_eq!</span>(<span class=\"hljs-title function_ invoke__\">format_duration</span>(Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">3_725</span>)), <span class=\"hljs-string\">&quot;01:02:05&quot;</span>);\n<span class=\"hljs-built_in\">assert_eq!</span>(<span class=\"hljs-title function_ invoke__\">format_duration</span>(Duration::<span class=\"hljs-title function_ invoke__\">from_secs</span>(<span class=\"hljs-number\">90_000</span>)), <span class=\"hljs-string\">&quot;1d 01:00:00&quot;</span>);",
  "name": "format_duration",
  "module": "progress",
  "kind": "fn",
  "signature": "pub fn format_duration(duration: Duration) -> String",
  "description": "Formats a duration as HH:MM:SS, with a 2d prefix from one day up.",
  "methods": []
 },
 {
  "name": "Rate",
  "module": "progress",
  "kind": "struct",
  "signature": "pub struct Rate { /* private fields */ }",
  "description": "Smoothed speed and time remaining.",
  "methods": [
   [
    "pub fn new(position: u64, now: Instant) -> Self",
    "Starts measuring at position. Pass the real starting point when resuming, so work done earlier does not count as speed."
   ],
   [
    "pub fn record(&mut self, position: u64, now: Instant)",
    "Records the current position. Moving backwards restarts the measurement."
   ],
   [
    "pub fn per_sec(&self, now: Instant) -> f64",
    "Units per second at now."
   ],
   [
    "pub fn eta(&self, total: u64, now: Instant) -> Option<Duration>",
    "Time left until total, or None while the speed is unknown."
   ]
  ]
 },
 {
  "name": "KeyModifiers",
  "module": "",
  "kind": "struct",
  "signature": "pub struct KeyModifiers(/* private fields */);",
  "description": "Represents key modifiers (shift, control, alt, etc.).",
  "methods": [
   [
    "pub const fn empty() -> KeyModifiers",
    "Get a flags value with all bits unset."
   ],
   [
    "pub const fn all() -> KeyModifiers",
    "Get a flags value with all known bits set."
   ],
   [
    "pub const fn bits(&self) -> u8",
    "Get the underlying bits value."
   ],
   [
    "pub const fn from_bits(bits: u8) -> Option<KeyModifiers>",
    "Convert from a bits value."
   ],
   [
    "pub const fn from_bits_truncate(bits: u8) -> KeyModifiers",
    "Convert from a bits value, unsetting any unknown bits."
   ],
   [
    "pub const fn from_bits_retain(bits: u8) -> KeyModifiers",
    "Convert from a bits value exactly."
   ],
   [
    "pub fn from_name(name: &str) -> Option<KeyModifiers>",
    "Get a flags value with the bits of a flag with the given name set."
   ],
   [
    "pub const fn is_empty(&self) -> bool",
    "Whether all bits in self are unset."
   ],
   [
    "pub const fn is_all(&self) -> bool",
    "Whether all known bits in this flags value are set."
   ],
   [
    "pub const fn intersects(&self, other: KeyModifiers) -> bool",
    "Whether any set bits in other are also set in self."
   ],
   [
    "pub const fn contains(&self, other: KeyModifiers) -> bool",
    "Whether all set bits in other are also set in self."
   ],
   [
    "pub fn insert(&mut self, other: KeyModifiers)",
    "The bitwise or (|) of the bits in self and other."
   ],
   [
    "pub fn remove(&mut self, other: KeyModifiers)",
    "The intersection of self with the complement of other (&!)."
   ],
   [
    "pub fn toggle(&mut self, other: KeyModifiers)",
    "The bitwise exclusive-or (^) of the bits in self and other."
   ],
   [
    "pub fn set(&mut self, other: KeyModifiers, value: bool)",
    "Call insert when value is true or remove when value is false."
   ],
   [
    "pub const fn intersection(self, other: KeyModifiers) -> KeyModifiers",
    "The bitwise and (&) of the bits in self and other."
   ],
   [
    "pub const fn union(self, other: KeyModifiers) -> KeyModifiers",
    "The bitwise or (|) of the bits in self and other."
   ],
   [
    "pub const fn difference(self, other: KeyModifiers) -> KeyModifiers",
    "The intersection of self with the complement of other (&!)."
   ],
   [
    "pub const fn symmetric_difference(self, other: KeyModifiers) -> KeyModifiers",
    "The bitwise exclusive-or (^) of the bits in self and other."
   ],
   [
    "pub const fn complement(self) -> KeyModifiers",
    "The bitwise negation (!) of the bits in self, truncating the result."
   ],
   [
    "pub const fn iter(&self) -> Iter<KeyModifiers> ⓘ",
    "Yield a set of contained flags values."
   ],
   [
    "pub const fn iter_names(&self) -> IterNames<KeyModifiers> ⓘ",
    "Yield a set of contained named flags values."
   ]
  ]
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::terminal::{DummyTerminal, TerminalInterface};\n<span class=\"hljs-keyword\">use</span> bubbletea_rs::Error;\n<span class=\"hljs-keyword\">use</span> std::sync::Arc;\n<span class=\"hljs-keyword\">use</span> tokio::sync::Mutex;\n\n<span class=\"hljs-comment\">// Create with no output (all operations are no-ops)</span>\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-keyword\">mut </span><span class=\"hljs-variable\">dummy</span> = DummyTerminal::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-literal\">None</span>)?;\n\n<span class=\"hljs-comment\">// These all succeed but do nothing</span>\ndummy.<span class=\"hljs-title function_ invoke__\">enter_raw_mode</span>()?;\ndummy.<span class=\"hljs-title function_ invoke__\">hide_cursor</span>()?;\ndummy.<span class=\"hljs-title function_ invoke__\">render</span>(<span class=\"hljs-string\">&quot;This won&#x27;t be displayed&quot;</span>).<span class=\"hljs-keyword\">await</span>?;",
  "name": "DummyTerminal",
  "module": "terminal",
  "kind": "struct",
  "signature": "pub struct DummyTerminal { /* private fields */ }",
  "description": "A no-op terminal implementation useful for tests and headless operation.",
  "methods": []
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::terminal::{Terminal, TerminalInterface};\n<span class=\"hljs-keyword\">use</span> bubbletea_rs::Error;\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-keyword\">mut </span><span class=\"hljs-variable\">terminal</span> = Terminal::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-literal\">None</span>)?;\n\n<span class=\"hljs-comment\">// Set up terminal for TUI mode</span>\nterminal.<span class=\"hljs-title function_ invoke__\">enter_raw_mode</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">enter_alt_screen</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">hide_cursor</span>()?;\n\n<span class=\"hljs-comment\">// Render some content</span>\nterminal.<span class=\"hljs-title function_ invoke__\">render</span>(<span class=\"hljs-string\">&quot;Hello, TUI world!&quot;</span>).<span class=\"hljs-keyword\">await</span>?;\n\n<span class=\"hljs-comment\">// Clean up (or rely on Drop)</span>\nterminal.<span class=\"hljs-title function_ invoke__\">show_cursor</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">exit_alt_screen</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">exit_raw_mode</span>()?;",
  "name": "Terminal",
  "module": "terminal",
  "kind": "struct",
  "signature": "pub struct Terminal { /* private fields */ }",
  "description": "Terminal state manager using crossterm for actual terminal control.",
  "methods": [
   [
    "pub fn new(\n    output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,\n) -> Result<Self, Error>",
    "Create a new Terminal instance."
   ]
  ]
 },
 {
  "example": "<span class=\"hljs-keyword\">use</span> bubbletea_rs::terminal::{TerminalInterface, Terminal};\n<span class=\"hljs-keyword\">use</span> bubbletea_rs::Error;\n\n<span class=\"hljs-keyword\">let</span> <span class=\"hljs-keyword\">mut </span><span class=\"hljs-variable\">terminal</span> = Terminal::<span class=\"hljs-title function_ invoke__\">new</span>(<span class=\"hljs-literal\">None</span>)?;\nterminal.<span class=\"hljs-title function_ invoke__\">enter_raw_mode</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">hide_cursor</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">render</span>(<span class=\"hljs-string\">&quot;Hello, world!&quot;</span>).<span class=\"hljs-keyword\">await</span>?;\nterminal.<span class=\"hljs-title function_ invoke__\">show_cursor</span>()?;\nterminal.<span class=\"hljs-title function_ invoke__\">exit_raw_mode</span>()?;",
  "name": "TerminalInterface",
  "module": "terminal",
  "kind": "trait",
  "signature": "pub trait TerminalInterface {\n    // Required methods\n    fn new(\n        output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,\n    ) -> Result<Self, Error>\n       where Self: Sized;\n    fn enter_raw_mode(&mut self) -> Result<(), Error>;\n    fn exit_raw_mode(&mut self) -> Result<(), Error>;\n    fn enter_alt_screen(&mut self) -> Result<(), Error>;\n    fn exit_alt_screen(&mut self) -> Result<(), Error>;\n    fn enable_mouse(&mut self) -> Result<(), Error>;\n    fn enable_mouse_cell_motion(&mut self) -> Result<(), Error>;\n    fn enable_mouse_all_motion(&mut self) -> Result<(), Error>;\n    fn disable_mouse(&mut self) -> Result<(), Error>;\n    fn enable_focus_reporting(&mut self) -> Result<(), Error>;\n    fn disable_focus_reporting(&mut self) -> Result<(), Error>;\n    fn enable_bracketed_paste(&mut self) -> Result<(), Error>;\n    fn disable_bracketed_paste(&mut self) -> Result<(), Error>;\n    fn show_cursor(&mut self) -> Result<(), Error>;\n    fn hide_cursor(&mut self) -> Result<(), Error>;\n    fn clear(&mut self) -> Result<(), Error>;\n    fn render<'a>(&'a mut self, content: &'a str) -> TerminalFuture<'a>;\n    fn size(&self) -> Result<(u16, u16), Error>;\n\n    // Provided methods\n    fn set_window_title(&mut self, _title: &str) -> Result<(), Error> { ... }\n    fn print_line<'a>(&'a mut self, _text: &'a str) -> TerminalFuture<'a> { ... }\n    fn print_formatted<'a>(&'a mut self, _text: &'a str) -> TerminalFuture<'a> { ... }\n    fn invalidate(&mut self) { ... }\n}",
  "description": "A trait for abstracting terminal operations.",
  "methods": [
   [
    "fn new(\n    output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,\n) -> Result<Self, Error>\nwhere\n    Self: Sized,",
    "Construct a new terminal implementation."
   ],
   [
    "fn enter_raw_mode(&mut self) -> Result<(), Error>",
    "Enable raw mode (disables canonical input processing)."
   ],
   [
    "fn exit_raw_mode(&mut self) -> Result<(), Error>",
    "Disable raw mode and restore canonical input processing."
   ],
   [
    "fn enter_alt_screen(&mut self) -> Result<(), Error>",
    "Enter the alternate screen buffer."
   ],
   [
    "fn exit_alt_screen(&mut self) -> Result<(), Error>",
    "Leave the alternate screen buffer."
   ],
   [
    "fn enable_mouse(&mut self) -> Result<(), Error>",
    "Enable basic mouse capture."
   ],
   [
    "fn enable_mouse_cell_motion(&mut self) -> Result<(), Error>",
    "Enable cell-motion mouse reporting."
   ],
   [
    "fn enable_mouse_all_motion(&mut self) -> Result<(), Error>",
    "Enable high-resolution mouse reporting."
   ],
   [
    "fn disable_mouse(&mut self) -> Result<(), Error>",
    "Disable all mouse capture modes."
   ],
   [
    "fn enable_focus_reporting(&mut self) -> Result<(), Error>",
    "Enable terminal focus change reporting."
   ],
   [
    "fn disable_focus_reporting(&mut self) -> Result<(), Error>",
    "Disable terminal focus change reporting."
   ],
   [
    "fn enable_bracketed_paste(&mut self) -> Result<(), Error>",
    "Enable bracketed paste mode."
   ],
   [
    "fn disable_bracketed_paste(&mut self) -> Result<(), Error>",
    "Disable bracketed paste mode."
   ],
   [
    "fn show_cursor(&mut self) -> Result<(), Error>",
    "Show the cursor if hidden."
   ],
   [
    "fn hide_cursor(&mut self) -> Result<(), Error>",
    "Hide the cursor if visible."
   ],
   [
    "fn clear(&mut self) -> Result<(), Error>",
    "Clear the visible screen contents."
   ],
   [
    "fn render<'a>(&'a mut self, content: &'a str) -> TerminalFuture<'a>",
    "Render the provided content to the terminal."
   ],
   [
    "fn size(&self) -> Result<(u16, u16), Error>",
    "Get the current terminal size as (columns, rows)."
   ],
   [
    "fn set_window_title(&mut self, _title: &str) -> Result<(), Error>",
    "Set the terminal window title."
   ],
   [
    "fn print_line<'a>(&'a mut self, _text: &'a str) -> TerminalFuture<'a>",
    "Print a line directly to the terminal output, bypassing the renderer."
   ],
   [
    "fn print_formatted<'a>(&'a mut self, _text: &'a str) -> TerminalFuture<'a>",
    "Print pre-formatted text directly to the terminal output without adding a trailing newline, bypassing the renderer."
   ],
   [
    "fn invalidate(&mut self)",
    "Forget what is on screen, so the next frame is drawn in full."
   ]
  ]
 },
 {
  "name": "TerminalFuture",
  "module": "terminal",
  "kind": "type",
  "signature": "pub type TerminalFuture<'a> = Pin<Box<dyn Future<Output = Result<(), Error>> + Send + 'a>>;",
  "description": "Boxed Send future returned by asynchronous TerminalInterface methods.",
  "methods": []
 }
];
