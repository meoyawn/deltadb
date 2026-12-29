; kuna decompile-project — delta-pty-helper
; arch: AARCH64:LE:64:v8A:default

; --- code section 0x100003a0c..0x100003ed0 ---

_main:  ; 0x100003a0c
; arg:   param_1 (int)
; arg:   param_2 (void *)
; stack: v3 @ [stack-0x40] (int)
; stack: v2 @ [stack-0x3c] (int)
; stack: v1 @ [stack-0x38] (unsigned long)
; stack: v4 @ [stack-0x30] (unsigned int)
; stack: v9 @ [stack-0x2c] (unsigned int)
; stack: v10 @ [stack-0x28] (unsigned int)
; stack: v11 @ [stack-0x24] (unsigned int)
; stack: local_50 @ [stack-0x50] (undefined16)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)
  100003a0c: ff 43 01 d1               sub        sp, sp, #0x50
  100003a10: f4 4f 03 a9               stp        x20, x19, [sp, #0x30]
  100003a14: fd 7b 04 a9               stp        x29, x30, [sp, #0x40]
  100003a18: fd 03 01 91               add        x29, sp, #0x40
  100003a1c: f3 03 01 aa               mov        x19, x1
  100003a20: f4 03 00 aa               mov        x20, x0
  100003a24: 60 00 80 52               mov        w0, #0x3
  100003a28: 21 00 80 52               mov        w1, #0x1
  100003a2c: 38 01 00 94               bl         0x100003f0c
  100003a30: 1f 04 00 31               cmn        w0, #0x1
  100003a34: 40 0b 00 54               b.eq       0x100003b9c
  100003a38: 08 00 00 32               orr        w8, w0, #0x1
  100003a3c: e8 03 00 f9               str        x8, [sp]
  100003a40: 60 00 80 52               mov        w0, #0x3
  100003a44: 41 00 80 52               mov        w1, #0x2
  100003a48: 31 01 00 94               bl         0x100003f0c
  100003a4c: 1f 04 00 31               cmn        w0, #0x1
  100003a50: 60 0a 00 54               b.eq       0x100003b9c
  100003a54: 9f 16 00 71               cmp        w20, #0x5
  100003a58: 8d 0b 00 54               b.le       0x100003bc8
  100003a5c: ff 0f 00 f9               str        xzr, [sp, #0x18]
  100003a60: 60 06 40 f9               ldr        x0, [x19, #0x8]
  100003a64: f4 63 00 91               add        x20, sp, #0x18
  100003a68: e1 63 00 91               add        x1, sp, #0x18
  100003a6c: 9a 00 00 94               bl         0x100003cd4
  100003a70: 1f 04 00 31               cmn        w0, #0x1
  100003a74: a0 0a 00 54               b.eq       0x100003bc8
  100003a78: 60 0a 40 f9               ldr        x0, [x19, #0x10]
  100003a7c: 81 02 7f b2               orr        x1, x20, #0x2
  100003a80: 95 00 00 94               bl         0x100003cd4
  100003a84: 1f 04 00 31               cmn        w0, #0x1
  100003a88: 00 0a 00 54               b.eq       0x100003bc8
  100003a8c: 60 0e 40 f9               ldr        x0, [x19, #0x18]
  100003a90: f4 63 00 91               add        x20, sp, #0x18
  100003a94: 81 02 7e b2               orr        x1, x20, #0x4
  100003a98: 8f 00 00 94               bl         0x100003cd4
  100003a9c: 1f 04 00 31               cmn        w0, #0x1
  100003aa0: 40 09 00 54               b.eq       0x100003bc8
  100003aa4: 60 12 40 f9               ldr        x0, [x19, #0x20]
  100003aa8: 81 06 7f b2               orr        x1, x20, #0x6
  100003aac: 8a 00 00 94               bl         0x100003cd4
  100003ab0: 1f 04 00 31               cmn        w0, #0x1
  100003ab4: a0 08 00 54               b.eq       0x100003bc8
  100003ab8: 08 00 80 12               mov        w8, #0xffffffff
  100003abc: e8 23 02 29               stp        w8, w8, [sp, #0x10]
  100003ac0: e0 53 00 91               add        x0, sp, #0x14
  100003ac4: e1 43 00 91               add        x1, sp, #0x10
  100003ac8: e4 63 00 91               add        x4, sp, #0x18
  100003acc: 02 00 80 d2               mov        x2, #0x0
  100003ad0: 03 00 80 d2               mov        x3, #0x0
  100003ad4: 14 01 00 94               bl         0x100003f24
  100003ad8: 1f 04 00 31               cmn        w0, #0x1
  100003adc: 60 09 00 54               b.eq       0x100003c08
  100003ae0: 1a 01 00 94               bl         0x100003f48
  100003ae4: 1f 04 00 31               cmn        w0, #0x1
  100003ae8: 20 0a 00 54               b.eq       0x100003c2c
  100003aec: e0 13 40 b9               ldr        w0, [sp, #0x10]
  100003af0: ff 03 00 f9               str        xzr, [sp]
  100003af4: 21 8c 8e 52               mov        w1, #0x7461
  100003af8: 01 00 a4 72               movk       w1, #0x2000, LSL #16
  100003afc: 07 01 00 94               bl         0x100003f18
  100003b00: 1f 04 00 31               cmn        w0, #0x1
  100003b04: 60 0a 00 54               b.eq       0x100003c50
  100003b08: e0 17 40 b9               ldr        w0, [sp, #0x14]
  100003b0c: 95 00 00 94               bl         0x100003d60
  100003b10: 1f 04 00 31               cmn        w0, #0x1
  100003b14: 00 07 00 54               b.eq       0x100003bf4
  100003b18: e0 17 40 b9               ldr        w0, [sp, #0x14]
  100003b1c: f3 00 00 94               bl         0x100003ee8
  100003b20: e0 13 40 b9               ldr        w0, [sp, #0x10]
  100003b24: 01 00 80 52               mov        w1, #0x0
  100003b28: f3 00 00 94               bl         0x100003ef4
  100003b2c: 1f 04 00 31               cmn        w0, #0x1
  100003b30: 20 0a 00 54               b.eq       0x100003c74
  100003b34: 34 8b 8a 52               mov        w20, #0x5459
  100003b38: 14 8a a8 72               movk       w20, #0x4450, LSL #16
  100003b3c: e0 13 40 b9               ldr        w0, [sp, #0x10]
  100003b40: 21 00 80 52               mov        w1, #0x1
  100003b44: ec 00 00 94               bl         0x100003ef4
  100003b48: 1f 04 00 31               cmn        w0, #0x1
  100003b4c: 60 0a 00 54               b.eq       0x100003c98
  100003b50: e0 13 40 b9               ldr        w0, [sp, #0x10]
  100003b54: 41 00 80 52               mov        w1, #0x2
  100003b58: e7 00 00 94               bl         0x100003ef4
  100003b5c: 1f 04 00 31               cmn        w0, #0x1
  100003b60: a0 0a 00 54               b.eq       0x100003cb4
  100003b64: e0 13 40 b9               ldr        w0, [sp, #0x10]
  100003b68: 1f 0c 00 71               cmp        w0, #0x3
  100003b6c: 4b 00 00 54               b.lt       0x100003b74
  100003b70: de 00 00 94               bl         0x100003ee8
  100003b74: 60 8e 42 f8               ldr        x0, [x19, #0x28]!
  100003b78: e1 03 13 aa               mov        x1, x19
  100003b7c: e1 00 00 94               bl         0x100003f00
  100003b80: d4 00 00 94               bl         0x100003ed0
  100003b84: 08 00 40 b9               ldr        w8, [x0]
  100003b88: f4 23 00 b9               str        w20, [sp, #0x20]
  100003b8c: 29 00 80 d2               mov        x9, #0x1
  100003b90: 49 00 a0 f2               movk       x9, #0x2, LSL #16
  100003b94: 29 01 c0 f2               movk       x9, #0x9, LSL #32
  100003b98: 4d 00 00 14               b          0x100003ccc
  100003b9c: cd 00 00 94               bl         0x100003ed0
  100003ba0: 08 00 40 b9               ldr        w8, [x0]
  100003ba4: 29 8b 8a d2               mov        x9, #0x5459
  100003ba8: 09 8a a8 f2               movk       x9, #0x4450, LSL #16
  100003bac: 29 00 c0 f2               movk       x9, #0x1, LSL #32
  100003bb0: 49 00 e0 f2               movk       x9, #0x2, LSL #48
  100003bb4: e9 13 00 f9               str        x9, [sp, #0x20]
  100003bb8: 49 00 80 52               mov        w9, #0x2
  100003bbc: e9 2b 00 b9               str        w9, [sp, #0x28]
  100003bc0: e8 2f 00 b9               str        w8, [sp, #0x2c]
  100003bc4: 09 00 00 14               b          0x100003be8
  100003bc8: 28 8b 8a d2               mov        x8, #0x5459
  100003bcc: 08 8a a8 f2               movk       x8, #0x4450, LSL #16
  100003bd0: 28 00 c0 f2               movk       x8, #0x1, LSL #32
  100003bd4: 48 00 e0 f2               movk       x8, #0x2, LSL #48
  100003bd8: e8 13 00 f9               str        x8, [sp, #0x20]
  100003bdc: 08 00 00 90               adrp       x8, 0x100003000
  100003be0: 00 b1 47 fd               ldr        d0, [x8, #0xf60]
  100003be4: e0 17 00 fd               str        d0, [sp, #0x28]
  100003be8: e0 83 00 91               add        x0, sp, #0x20
  100003bec: 01 02 80 52               mov        w1, #0x10
  100003bf0: 99 00 00 94               bl         0x100003e54
  100003bf4: e0 0f 80 52               mov        w0, #0x7f
  100003bf8: fd 7b 44 a9               ldp        x29, x30, [sp, #0x40]
  100003bfc: f4 4f 43 a9               ldp        x20, x19, [sp, #0x30]
  100003c00: ff 43 01 91               add        sp, sp, #0x50
  100003c04: c0 03 5f d6               ret
  100003c08: b2 00 00 94               bl         0x100003ed0
  100003c0c: 08 00 40 b9               ldr        w8, [x0]
  100003c10: 29 8b 8a d2               mov        x9, #0x5459
  100003c14: 09 8a a8 f2               movk       x9, #0x4450, LSL #16
  100003c18: 29 00 c0 f2               movk       x9, #0x1, LSL #32
  100003c1c: 49 00 e0 f2               movk       x9, #0x2, LSL #48
  100003c20: e9 13 00 f9               str        x9, [sp, #0x20]
  100003c24: 69 00 80 52               mov        w9, #0x3
  100003c28: e5 ff ff 17               b          0x100003bbc
  100003c2c: a9 00 00 94               bl         0x100003ed0
  100003c30: 08 00 40 b9               ldr        w8, [x0]
  100003c34: 29 8b 8a d2               mov        x9, #0x5459
  100003c38: 09 8a a8 f2               movk       x9, #0x4450, LSL #16
  100003c3c: 29 00 c0 f2               movk       x9, #0x1, LSL #32
  100003c40: 49 00 e0 f2               movk       x9, #0x2, LSL #48
  100003c44: e9 13 00 f9               str        x9, [sp, #0x20]
  100003c48: 89 00 80 52               mov        w9, #0x4
  100003c4c: dc ff ff 17               b          0x100003bbc
  100003c50: a0 00 00 94               bl         0x100003ed0
  100003c54: 08 00 40 b9               ldr        w8, [x0]
  100003c58: 29 8b 8a d2               mov        x9, #0x5459
  100003c5c: 09 8a a8 f2               movk       x9, #0x4450, LSL #16
  100003c60: 29 00 c0 f2               movk       x9, #0x1, LSL #32
  100003c64: 49 00 e0 f2               movk       x9, #0x2, LSL #48
  100003c68: e9 13 00 f9               str        x9, [sp, #0x20]
  100003c6c: a9 00 80 52               mov        w9, #0x5
  100003c70: d3 ff ff 17               b          0x100003bbc
  100003c74: 97 00 00 94               bl         0x100003ed0
  100003c78: 08 00 40 b9               ldr        w8, [x0]
  100003c7c: 29 8b 8a d2               mov        x9, #0x5459
  100003c80: 09 8a a8 f2               movk       x9, #0x4450, LSL #16
  100003c84: 29 00 c0 f2               movk       x9, #0x1, LSL #32
  100003c88: 49 00 e0 f2               movk       x9, #0x2, LSL #48
  100003c8c: e9 13 00 f9               str        x9, [sp, #0x20]
  100003c90: c9 00 80 52               mov        w9, #0x6
  100003c94: ca ff ff 17               b          0x100003bbc
  100003c98: 8e 00 00 94               bl         0x100003ed0
  100003c9c: 08 00 40 b9               ldr        w8, [x0]
  100003ca0: f4 23 00 b9               str        w20, [sp, #0x20]
  100003ca4: 29 00 80 d2               mov        x9, #0x1
  100003ca8: 49 00 a0 f2               movk       x9, #0x2, LSL #16
  100003cac: e9 00 c0 f2               movk       x9, #0x7, LSL #32
  100003cb0: 07 00 00 14               b          0x100003ccc
  100003cb4: 87 00 00 94               bl         0x100003ed0
  100003cb8: 08 00 40 b9               ldr        w8, [x0]
  100003cbc: f4 23 00 b9               str        w20, [sp, #0x20]
  100003cc0: 29 00 80 d2               mov        x9, #0x1
  100003cc4: 49 00 a0 f2               movk       x9, #0x2, LSL #16
  100003cc8: 09 01 c0 f2               movk       x9, #0x8, LSL #32
  100003ccc: e9 43 02 f8               stur       x9, [sp, #0x24]
  100003cd0: bc ff ff 17               b          0x100003bc0

_parse_size:  ; 0x100003cd4
; arg:   param_1 (char *)
; arg:   param_2 (unsigned short *)
; stack: v1 @ [stack-0x38] (char *)
; stack: local_40 @ [stack-0x40] (undefined8)
; stack: local_30 @ [stack-0x30] (undefined8)
; stack: local_28 @ [stack-0x28] (undefined8)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)
  100003cd4: ff 03 01 d1               sub        sp, sp, #0x40
  100003cd8: f6 57 01 a9               stp        x22, x21, [sp, #0x10]
  100003cdc: f4 4f 02 a9               stp        x20, x19, [sp, #0x20]
  100003ce0: fd 7b 03 a9               stp        x29, x30, [sp, #0x30]
  100003ce4: fd c3 00 91               add        x29, sp, #0x30
  100003ce8: f3 03 01 aa               mov        x19, x1
  100003cec: f4 03 00 aa               mov        x20, x0
  100003cf0: ff 07 00 f9               str        xzr, [sp, #0x8]
  100003cf4: 77 00 00 94               bl         0x100003ed0
  100003cf8: 1f 00 00 b9               str        wzr, [x0]
  100003cfc: e1 23 00 91               add        x1, sp, #0x8
  100003d00: e0 03 14 aa               mov        x0, x20
  100003d04: 42 01 80 52               mov        w2, #0xa
  100003d08: 93 00 00 94               bl         0x100003f54
  100003d0c: f5 03 00 aa               mov        x21, x0
  100003d10: 70 00 00 94               bl         0x100003ed0
  100003d14: 08 00 40 b9               ldr        w8, [x0]
  100003d18: e8 00 00 34               cbz        w8, 0x100003d34
  100003d1c: 00 00 80 12               mov        w0, #0xffffffff
  100003d20: fd 7b 43 a9               ldp        x29, x30, [sp, #0x30]
  100003d24: f4 4f 42 a9               ldp        x20, x19, [sp, #0x20]
  100003d28: f6 57 41 a9               ldp        x22, x21, [sp, #0x10]
  100003d2c: ff 03 01 91               add        sp, sp, #0x40
  100003d30: c0 03 5f d6               ret
  100003d34: e8 07 40 f9               ldr        x8, [sp, #0x8]
  100003d38: 1f 01 14 eb               cmp        x8, x20
  100003d3c: 00 ff ff 54               b.eq       0x100003d1c
  100003d40: 08 01 40 39               ldrb       w8, [x8]
  100003d44: 1f 01 00 71               cmp        w8, #0x0
  100003d48: a8 fe 50 d3               lsr        x8, x21, #0x10
  100003d4c: 00 09 40 fa               ccmp       x8, #0x0, #0x0, eq
  100003d50: 61 fe ff 54               b.ne       0x100003d1c
  100003d54: 00 00 80 52               mov        w0, #0x0
  100003d58: 75 02 00 79               strh       w21, [x19]
  100003d5c: f1 ff ff 17               b          0x100003d20

_send_master:  ; 0x100003d60
; arg:   param_1 (unsigned int)
; stack: v1 @ [stack-0x80] (unsigned long)
; stack: v7 @ [stack-0x78] (unsigned int)
; stack: v8 @ [stack-0x70] (unsigned long *)
; stack: v9 @ [stack-0x68] (unsigned int)
; stack: v10 @ [stack-0x60] (unsigned long *)
; stack: v11 @ [stack-0x58] (unsigned long)
; stack: v3 @ [stack-0x50] (unsigned long *)
; stack: v12 @ [stack-0x48] (unsigned long)
; stack: v2 @ [stack-0x40] (unsigned long)
; stack: v13 @ [stack-0x38] (unsigned long)
; stack: v4 @ [stack-0x28] (unsigned long)
; stack: v14 @ [stack-0x20] (unsigned int)
; stack: v15 @ [stack-0x1c] (unsigned int)
; stack: v16 @ [stack-0x18] (long)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)
  100003d60: ff 03 02 d1               sub        sp, sp, #0x80
  100003d64: fd 7b 07 a9               stp        x29, x30, [sp, #0x70]
  100003d68: fd c3 01 91               add        x29, sp, #0x70
  100003d6c: 08 00 00 b0               adrp       x8, 0x100004000
  100003d70: 08 09 40 f9               ldr        x8, [x8, #0x10]
  100003d74: 08 01 40 f9               ldr        x8, [x8]
  100003d78: a8 83 1f f8               stur       x8, [x29, #-0x8]
  100003d7c: 08 00 00 90               adrp       x8, 0x100003000
  100003d80: 08 01 3e 91               add        x8, x8, #0xf80
  100003d84: 00 01 c0 3d               ldr        q0, [x8]
  100003d88: a0 03 9d 3c               stur       q0, [x29, #-0x30]
  100003d8c: a8 c3 00 d1               sub        x8, x29, #0x30
  100003d90: 09 02 80 52               mov        w9, #0x10
  100003d94: e8 27 03 a9               stp        x8, x9, [sp, #0x30]
  100003d98: ff 03 00 f9               str        xzr, [sp]
  100003d9c: ff 0b 00 b9               str        wzr, [sp, #0x8]
  100003da0: e8 c3 00 91               add        x8, sp, #0x30
  100003da4: e8 0b 00 f9               str        x8, [sp, #0x10]
  100003da8: 28 00 80 52               mov        w8, #0x1
  100003dac: e8 1b 00 b9               str        w8, [sp, #0x18]
  100003db0: a9 63 00 d1               sub        x9, x29, #0x18
  100003db4: e9 13 00 f9               str        x9, [sp, #0x20]
  100003db8: 09 00 00 90               adrp       x9, 0x100003000
  100003dbc: 20 b5 47 fd               ldr        d0, [x9, #0xf68]
  100003dc0: e0 17 00 fd               str        d0, [sp, #0x28]
  100003dc4: 09 00 00 90               adrp       x9, 0x100003000
  100003dc8: 20 b9 47 fd               ldr        d0, [x9, #0xf70]
  100003dcc: a0 83 1e fc               stur       d0, [x29, #-0x18]
  100003dd0: a8 03 3e 29               stp        w8, w0, [x29, #-0x10]
  100003dd4: e1 03 00 91               mov        x1, sp
  100003dd8: 60 00 80 52               mov        w0, #0x3
  100003ddc: 02 00 80 52               mov        w2, #0x0
  100003de0: 57 00 00 94               bl         0x100003f3c
  100003de4: 1f 04 00 b1               cmn        x0, #0x1
  100003de8: c1 00 00 54               b.ne       0x100003e00
  100003dec: 39 00 00 94               bl         0x100003ed0
  100003df0: 08 00 40 b9               ldr        w8, [x0]
  100003df4: 1f 11 00 71               cmp        w8, #0x4
  100003df8: e0 fe ff 54               b.eq       0x100003dd4
  100003dfc: 04 00 00 14               b          0x100003e0c
  100003e00: 08 44 00 d1               sub        x8, x0, #0x11
  100003e04: 1f 41 00 b1               cmn        x8, #0x10
  100003e08: 62 00 00 54               b.cs       0x100003e14
  100003e0c: 00 00 80 12               mov        w0, #0xffffffff
  100003e10: 07 00 00 14               b          0x100003e2c
  100003e14: a8 c3 00 d1               sub        x8, x29, #0x30
  100003e18: 08 01 00 8b               add        x8, x8, x0
  100003e1c: 09 02 80 52               mov        w9, #0x10
  100003e20: 21 01 00 cb               sub        x1, x9, x0
  100003e24: e0 03 08 aa               mov        x0, x8
  100003e28: 0b 00 00 94               bl         0x100003e54
  100003e2c: a8 83 5f f8               ldur       x8, [x29, #-0x8]
  100003e30: 09 00 00 b0               adrp       x9, 0x100004000
  100003e34: 29 09 40 f9               ldr        x9, [x9, #0x10]
  100003e38: 29 01 40 f9               ldr        x9, [x9]
  100003e3c: 3f 01 08 eb               cmp        x9, x8
  100003e40: 81 00 00 54               b.ne       0x100003e50
  100003e44: fd 7b 47 a9               ldp        x29, x30, [sp, #0x70]
  100003e48: ff 03 02 91               add        sp, sp, #0x80
  100003e4c: c0 03 5f d6               ret
  100003e50: 23 00 00 94               bl         0x100003edc

_send_bytes:  ; 0x100003e54
; arg:   param_1 (void *)
; arg:   param_2 (unsigned long)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)
  100003e54: 21 03 00 b4               cbz        x1, 0x100003eb8
  100003e58: f4 4f be a9               stp        x20, x19, [sp, #-0x20]!
  100003e5c: fd 7b 01 a9               stp        x29, x30, [sp, #0x10]
  100003e60: fd 43 00 91               add        x29, sp, #0x10
  100003e64: f3 03 01 aa               mov        x19, x1
  100003e68: f4 03 00 aa               mov        x20, x0
  100003e6c: 60 00 80 52               mov        w0, #0x3
  100003e70: e1 03 14 aa               mov        x1, x20
  100003e74: e2 03 13 aa               mov        x2, x19
  100003e78: 03 00 80 52               mov        w3, #0x0
  100003e7c: 2d 00 00 94               bl         0x100003f30
  100003e80: 1f 04 00 f1               cmp        x0, #0x1
  100003e84: 8b 00 00 54               b.lt       0x100003e94
  100003e88: 94 02 00 8b               add        x20, x20, x0
  100003e8c: 73 02 00 cb               sub        x19, x19, x0
  100003e90: 07 00 00 14               b          0x100003eac
  100003e94: 1f 04 00 b1               cmn        x0, #0x1
  100003e98: 41 01 00 54               b.ne       0x100003ec0
  100003e9c: 0d 00 00 94               bl         0x100003ed0
  100003ea0: 08 00 40 b9               ldr        w8, [x0]
  100003ea4: 1f 11 00 71               cmp        w8, #0x4
  100003ea8: c1 00 00 54               b.ne       0x100003ec0
  100003eac: 13 fe ff b5               cbnz       x19, 0x100003e6c
  100003eb0: 00 00 80 52               mov        w0, #0x0
  100003eb4: 04 00 00 14               b          0x100003ec4
  100003eb8: 00 00 80 52               mov        w0, #0x0
  100003ebc: c0 03 5f d6               ret
  100003ec0: 00 00 80 12               mov        w0, #0xffffffff
  100003ec4: fd 7b 41 a9               ldp        x29, x30, [sp, #0x10]
  100003ec8: f4 4f c2 a8               ldp        x20, x19, [sp], #0x20
  100003ecc: c0 03 5f d6               ret

; --- code section 0x100003ed0..0x100003f60 ---

__error:  ; 0x100003ed0
  100003ed0: 10 00 00 b0               adrp       x16, 0x100004000
  100003ed4: 10 02 40 f9               ldr        x16, [x16]
  100003ed8: 00 02 1f d6               br         x16

__stack_chk_fail:  ; 0x100003edc
  100003edc: 10 00 00 b0               adrp       x16, 0x100004000
  100003ee0: 10 06 40 f9               ldr        x16, [x16, #0x8]
  100003ee4: 00 02 1f d6               br         x16

close:  ; 0x100003ee8
; arg:   param_1 (int)
  100003ee8: 10 00 00 b0               adrp       x16, 0x100004000
  100003eec: 10 0e 40 f9               ldr        x16, [x16, #0x18]
  100003ef0: 00 02 1f d6               br         x16

dup2:  ; 0x100003ef4
; arg:   param_1 (int)
; arg:   param_2 (int)
  100003ef4: 10 00 00 b0               adrp       x16, 0x100004000
  100003ef8: 10 12 40 f9               ldr        x16, [x16, #0x20]
  100003efc: 00 02 1f d6               br         x16

execvp:  ; 0x100003f00
; arg:   param_1 (char *)
; arg:   param_2 (char **)
  100003f00: 10 00 00 b0               adrp       x16, 0x100004000
  100003f04: 10 16 40 f9               ldr        x16, [x16, #0x28]
  100003f08: 00 02 1f d6               br         x16

fcntl:  ; 0x100003f0c
; arg:   param_1 (int)
; arg:   param_2 (int)
  100003f0c: 10 00 00 b0               adrp       x16, 0x100004000
  100003f10: 10 1a 40 f9               ldr        x16, [x16, #0x30]
  100003f14: 00 02 1f d6               br         x16

ioctl:  ; 0x100003f18
; arg:   param_1 (int)
; arg:   param_2 (unsigned long)
  100003f18: 10 00 00 b0               adrp       x16, 0x100004000
  100003f1c: 10 1e 40 f9               ldr        x16, [x16, #0x38]
  100003f20: 00 02 1f d6               br         x16

openpty:  ; 0x100003f24
  100003f24: 10 00 00 b0               adrp       x16, 0x100004000
  100003f28: 10 22 40 f9               ldr        x16, [x16, #0x40]
  100003f2c: 00 02 1f d6               br         x16

send:  ; 0x100003f30
; arg:   param_1 (int)
; arg:   param_2 (void *)
; arg:   param_3 (unsigned long)
; arg:   param_4 (int)
  100003f30: 10 00 00 b0               adrp       x16, 0x100004000
  100003f34: 10 26 40 f9               ldr        x16, [x16, #0x48]
  100003f38: 00 02 1f d6               br         x16

sendmsg:  ; 0x100003f3c
; arg:   param_1 (int)
; arg:   param_2 (void *)
; arg:   param_3 (int)
  100003f3c: 10 00 00 b0               adrp       x16, 0x100004000
  100003f40: 10 2a 40 f9               ldr        x16, [x16, #0x50]
  100003f44: 00 02 1f d6               br         x16

setsid:  ; 0x100003f48
  100003f48: 10 00 00 b0               adrp       x16, 0x100004000
  100003f4c: 10 2e 40 f9               ldr        x16, [x16, #0x58]
  100003f50: 00 02 1f d6               br         x16

strtoul:  ; 0x100003f54
; arg:   param_1 (char *)
; arg:   param_2 (char **)
; arg:   param_3 (int)
  100003f54: 10 00 00 b0               adrp       x16, 0x100004000
  100003f58: 10 32 40 f9               ldr        x16, [x16, #0x60]
  100003f5c: 00 02 1f d6               br         x16

; --- data ---

Reset:  ; 0x0
  00000000: 00                                               |.|

dat_100003f60:  ; 0x100003f60
  100003f60: 01 00 00 00 16 00 00 00                          |........|

dat_100003f68:  ; 0x100003f68
  100003f68: 10 00 00 00 00 00 00 00                          |........|

dat_100003f70:  ; 0x100003f70
  100003f70: 10 00 00 00 ff ff 00 00 00 00 00 00 00 00 00 00  |................|

dat_100003f80:  ; 0x100003f80
  100003f80: 59 54 50 44 01 00 01 00                          |YTPD....|

dat_100003f88:  ; 0x100003f88
  100003f88: 00 00 00 00 00 00 00 00                          |........|

dat_100004010:  ; 0x100004010
  100004010: 02 00 00 00 00 00 10 80 03 00 00 00 00 00 10 80  |................|
  100004020: 04 00 00 00 00 00 10 80 05 00 00 00 00 00 10 80  |................|
