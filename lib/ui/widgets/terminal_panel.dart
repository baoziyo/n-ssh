import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:xterm/xterm.dart';
import '../../ffi/isolate_bridge.dart';
import '../../providers/terminal_provider.dart';

class TerminalPanel extends StatefulWidget {
  final int sessionId;
  final IsolateBridge bridge;

  const TerminalPanel({
    super.key,
    required this.sessionId,
    required this.bridge,
  });

  @override
  State<TerminalPanel> createState() => _TerminalPanelState();
}

class _TerminalPanelState extends State<TerminalPanel> {
  final _terminal = Terminal(maxLines: 10000);
  StreamSubscription<Uint8List>? _outputSub;
  int _lastRows = 24;
  int _lastCols = 80;
  Timer? _resizeTimer;

  @override
  void initState() {
    super.initState();

    // 终端输入（xterm 4.x 的 onOutput 接收 String） → Rust shell write
    _terminal.onOutput = (String data) {
      widget.bridge.shellWrite(widget.sessionId, utf8.encode(data));
    };

    // Rust 终端输出（Uint8List） → xterm.dart（xterm 4.x write 接收 String）
    _outputSub = terminalProvider.output(widget.sessionId).listen((data) {
      _terminal.write(utf8.decode(data));
    });

    terminalProvider.setInputHandler((data) {
      widget.bridge.shellWrite(widget.sessionId, data);
    });
  }

  void _onResize(double width, double height) {
    final cols = (width / 9).floor().clamp(10, 500);
    final rows = (height / 18).floor().clamp(5, 200);

    if (cols != _lastCols || rows != _lastRows) {
      _lastCols = cols;
      _lastRows = rows;

      _resizeTimer?.cancel();
      _resizeTimer = Timer(const Duration(milliseconds: 100), () {
        widget.bridge.shellResize(widget.sessionId, rows, cols);
      });
    }
  }

  @override
  void dispose() {
    _outputSub?.cancel();
    _resizeTimer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        _onResize(constraints.maxWidth, constraints.maxHeight);
        return TerminalView(
          _terminal,
          padding: const EdgeInsets.all(4),
          backgroundOpacity: 1,
        );
      },
    );
  }
}
