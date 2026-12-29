; parse_config_bool @ 0x105e50b04, 1004 bytes
  105e50b04: c0 0a 00 b4               cbz        x0, 0x105e50c5c
  105e50b08: 3f 08 00 f1               cmp        x1, #0x2
  105e50b0c: cd 04 00 54               b.le       0x105e50ba4
  105e50b10: 3f 0c 00 f1               cmp        x1, #0x3
  105e50b14: 40 07 00 54               b.eq       0x105e50bfc
  105e50b18: 3f 14 00 f1               cmp        x1, #0x5
  105e50b1c: 40 0a 00 54               b.eq       0x105e50c64
  105e50b20: 3f 10 00 f1               cmp        x1, #0x4
  105e50b24: c1 10 00 54               b.ne       0x105e50d3c
  105e50b28: 09 00 40 39               ldrb       w9, [x0]
  105e50b2c: 2a 05 01 51               sub        w10, w9, #0x41
  105e50b30: 08 04 80 52               mov        w8, #0x20
  105e50b34: 5f 69 00 71               cmp        w10, #0x1a
  105e50b38: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50b3c: 49 01 09 2a               orr        w9, w10, w9
  105e50b40: 3f d1 01 71               cmp        w9, #0x74
  105e50b44: c1 0f 00 54               b.ne       0x105e50d3c
  105e50b48: 09 04 40 39               ldrb       w9, [x0, #0x1]
  105e50b4c: 2a 05 01 51               sub        w10, w9, #0x41
  105e50b50: 5f 69 00 71               cmp        w10, #0x1a
  105e50b54: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50b58: 08 01 09 2a               orr        w8, w8, w9
  105e50b5c: 1f c9 01 71               cmp        w8, #0x72
  105e50b60: e1 0e 00 54               b.ne       0x105e50d3c
  105e50b64: 09 08 40 39               ldrb       w9, [x0, #0x2]
  105e50b68: 2a 05 01 51               sub        w10, w9, #0x41
  105e50b6c: 08 04 80 52               mov        w8, #0x20
  105e50b70: 5f 69 00 71               cmp        w10, #0x1a
  105e50b74: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50b78: 49 01 09 2a               orr        w9, w10, w9
  105e50b7c: 3f d5 01 71               cmp        w9, #0x75
  105e50b80: e1 0d 00 54               b.ne       0x105e50d3c
  105e50b84: 09 0c 40 39               ldrb       w9, [x0, #0x3]
  105e50b88: 2a 05 01 51               sub        w10, w9, #0x41
  105e50b8c: 5f 69 00 71               cmp        w10, #0x1a
  105e50b90: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50b94: 08 01 09 2a               orr        w8, w8, w9
  105e50b98: 1f 95 01 71               cmp        w8, #0x65
  105e50b9c: 00 06 00 54               b.eq       0x105e50c5c
  105e50ba0: 67 00 00 14               b          0x105e50d3c
  105e50ba4: 41 13 00 b4               cbz        x1, 0x105e50e0c
  105e50ba8: 3f 08 00 f1               cmp        x1, #0x2
  105e50bac: 81 0c 00 54               b.ne       0x105e50d3c
  105e50bb0: 09 00 40 39               ldrb       w9, [x0]
  105e50bb4: 2a 05 01 51               sub        w10, w9, #0x41
  105e50bb8: 08 04 80 52               mov        w8, #0x20
  105e50bbc: 5f 69 00 71               cmp        w10, #0x1a
  105e50bc0: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50bc4: 49 01 09 2a               orr        w9, w10, w9
  105e50bc8: 3f b9 01 71               cmp        w9, #0x6e
  105e50bcc: 20 11 00 54               b.eq       0x105e50df0
  105e50bd0: 3f bd 01 71               cmp        w9, #0x6f
  105e50bd4: 41 0b 00 54               b.ne       0x105e50d3c
  105e50bd8: 08 04 40 39               ldrb       w8, [x0, #0x1]
  105e50bdc: 09 05 01 51               sub        w9, w8, #0x41
  105e50be0: 0a 04 80 52               mov        w10, #0x20
  105e50be4: 3f 69 00 71               cmp        w9, #0x1a
  105e50be8: 49 31 9f 1a               csel       w9, w10, wzr, cc
  105e50bec: 28 01 08 2a               orr        w8, w9, w8
  105e50bf0: 1f b9 01 71               cmp        w8, #0x6e
  105e50bf4: 40 03 00 54               b.eq       0x105e50c5c
  105e50bf8: 51 00 00 14               b          0x105e50d3c
  105e50bfc: 09 00 40 39               ldrb       w9, [x0]
  105e50c00: 2a 05 01 51               sub        w10, w9, #0x41
  105e50c04: 08 04 80 52               mov        w8, #0x20
  105e50c08: 5f 69 00 71               cmp        w10, #0x1a
  105e50c0c: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50c10: 49 01 09 2a               orr        w9, w10, w9
  105e50c14: 3f bd 01 71               cmp        w9, #0x6f
  105e50c18: 40 07 00 54               b.eq       0x105e50d00
  105e50c1c: 3f e5 01 71               cmp        w9, #0x79
  105e50c20: e1 08 00 54               b.ne       0x105e50d3c
  105e50c24: 09 04 40 39               ldrb       w9, [x0, #0x1]
  105e50c28: 2a 05 01 51               sub        w10, w9, #0x41
  105e50c2c: 5f 69 00 71               cmp        w10, #0x1a
  105e50c30: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50c34: 49 01 09 2a               orr        w9, w10, w9
  105e50c38: 3f 95 01 71               cmp        w9, #0x65
  105e50c3c: 01 08 00 54               b.ne       0x105e50d3c
  105e50c40: 09 08 40 39               ldrb       w9, [x0, #0x2]
  105e50c44: 2a 05 01 51               sub        w10, w9, #0x41
  105e50c48: 5f 69 00 71               cmp        w10, #0x1a
  105e50c4c: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50c50: 08 01 09 2a               orr        w8, w8, w9
  105e50c54: 1f cd 01 71               cmp        w8, #0x73
  105e50c58: 21 07 00 54               b.ne       0x105e50d3c
  105e50c5c: 20 00 80 52               mov        w0, #0x1
  105e50c60: c0 03 5f d6               ret
  105e50c64: 09 00 40 39               ldrb       w9, [x0]
  105e50c68: 2a 05 01 51               sub        w10, w9, #0x41
  105e50c6c: 08 04 80 52               mov        w8, #0x20
  105e50c70: 5f 69 00 71               cmp        w10, #0x1a
  105e50c74: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50c78: 49 01 09 2a               orr        w9, w10, w9
  105e50c7c: 3f 99 01 71               cmp        w9, #0x66
  105e50c80: e1 05 00 54               b.ne       0x105e50d3c
  105e50c84: 09 04 40 39               ldrb       w9, [x0, #0x1]
  105e50c88: 2a 05 01 51               sub        w10, w9, #0x41
  105e50c8c: 5f 69 00 71               cmp        w10, #0x1a
  105e50c90: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50c94: 08 01 09 2a               orr        w8, w8, w9
  105e50c98: 1f 85 01 71               cmp        w8, #0x61
  105e50c9c: 01 05 00 54               b.ne       0x105e50d3c
  105e50ca0: 09 08 40 39               ldrb       w9, [x0, #0x2]
  105e50ca4: 2a 05 01 51               sub        w10, w9, #0x41
  105e50ca8: 08 04 80 52               mov        w8, #0x20
  105e50cac: 5f 69 00 71               cmp        w10, #0x1a
  105e50cb0: 0a 31 9f 1a               csel       w10, w8, wzr, cc
  105e50cb4: 49 01 09 2a               orr        w9, w10, w9
  105e50cb8: 3f b1 01 71               cmp        w9, #0x6c
  105e50cbc: 01 04 00 54               b.ne       0x105e50d3c
  105e50cc0: 09 0c 40 39               ldrb       w9, [x0, #0x3]
  105e50cc4: 2a 05 01 51               sub        w10, w9, #0x41
  105e50cc8: 5f 69 00 71               cmp        w10, #0x1a
  105e50ccc: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50cd0: 08 01 09 2a               orr        w8, w8, w9
  105e50cd4: 1f cd 01 71               cmp        w8, #0x73
  105e50cd8: 21 03 00 54               b.ne       0x105e50d3c
  105e50cdc: 08 10 40 39               ldrb       w8, [x0, #0x4]
  105e50ce0: 09 05 01 51               sub        w9, w8, #0x41
  105e50ce4: 0a 04 80 52               mov        w10, #0x20
  105e50ce8: 3f 69 00 71               cmp        w9, #0x1a
  105e50cec: 49 31 9f 1a               csel       w9, w10, wzr, cc
  105e50cf0: 28 01 08 2a               orr        w8, w9, w8
  105e50cf4: 1f 95 01 71               cmp        w8, #0x65
  105e50cf8: 21 02 00 54               b.ne       0x105e50d3c
  105e50cfc: 44 00 00 14               b          0x105e50e0c
  105e50d00: 09 04 40 39               ldrb       w9, [x0, #0x1]
  105e50d04: 2a 05 01 51               sub        w10, w9, #0x41
  105e50d08: 5f 69 00 71               cmp        w10, #0x1a
  105e50d0c: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50d10: 08 01 09 2a               orr        w8, w8, w9
  105e50d14: 1f 99 01 71               cmp        w8, #0x66
  105e50d18: 21 01 00 54               b.ne       0x105e50d3c
  105e50d1c: 08 08 40 39               ldrb       w8, [x0, #0x2]
  105e50d20: 09 05 01 51               sub        w9, w8, #0x41
  105e50d24: 0a 04 80 52               mov        w10, #0x20
  105e50d28: 3f 69 00 71               cmp        w9, #0x1a
  105e50d2c: 49 31 9f 1a               csel       w9, w10, wzr, cc
  105e50d30: 28 01 08 2a               orr        w8, w9, w8
  105e50d34: 1f 99 01 71               cmp        w8, #0x66
  105e50d38: a0 06 00 54               b.eq       0x105e50e0c
  105e50d3c: ff c3 00 d1               sub        sp, sp, #0x30
  105e50d40: fd 7b 02 a9               stp        x29, x30, [sp, #0x20]
  105e50d44: fd 83 00 91               add        x29, sp, #0x20
  105e50d48: e8 23 00 91               add        x8, sp, #0x8
  105e50d4c: 12 71 3b 94               bl         0x106d2d194
  105e50d50: e8 07 40 f9               ldr        x8, [sp, #0x8]
  105e50d54: 1f 05 00 f1               cmp        x8, #0x1
  105e50d58: a1 00 00 54               b.ne       0x105e50d6c
  105e50d5c: 40 00 80 52               mov        w0, #0x2
  105e50d60: fd 7b 42 a9               ldp        x29, x30, [sp, #0x20]
  105e50d64: ff c3 00 91               add        sp, sp, #0x30
  105e50d68: c0 03 5f d6               ret
  105e50d6c: e0 07 41 a9               ldp        x0, x1, [sp, #0x10]
  105e50d70: a4 62 fe 97               bl         0x105de9800
  105e50d74: 61 0b 00 b4               cbz        x1, 0x105e50ee0
  105e50d78: e8 03 00 aa               mov        x8, x0
  105e50d7c: 29 04 00 f1               subs       x9, x1, #0x1
  105e50d80: 01 01 00 54               b.ne       0x105e50da0
  105e50d84: 0a 01 40 39               ldrb       w10, [x8]
  105e50d88: 40 00 80 52               mov        w0, #0x2
  105e50d8c: 5f ad 00 71               cmp        w10, #0x2b
  105e50d90: 80 fe ff 54               b.eq       0x105e50d60
  105e50d94: 5f b5 00 71               cmp        w10, #0x2d
  105e50d98: 40 fe ff 54               b.eq       0x105e50d60
  105e50d9c: 02 00 00 14               b          0x105e50da4
  105e50da0: 0a 01 40 39               ldrb       w10, [x8]
  105e50da4: 5f b5 00 71               cmp        w10, #0x2d
  105e50da8: 60 03 00 54               b.eq       0x105e50e14
  105e50dac: 5f ad 00 71               cmp        w10, #0x2b
  105e50db0: 29 10 89 9a               csel       x9, x1, x9, ne
  105e50db4: 0a 15 88 9a               cinc       x10, x8, eq
  105e50db8: 3f 41 00 f1               cmp        x9, #0x10
  105e50dbc: a2 04 00 54               b.cs       0x105e50e50
  105e50dc0: 08 00 80 d2               mov        x8, #0x0
  105e50dc4: 49 08 00 b4               cbz        x9, 0x105e50ecc
  105e50dc8: 4b 01 80 52               mov        w11, #0xa
  105e50dcc: 4c 15 40 38               ldrb       w12, [x10], #0x1
  105e50dd0: 8c c1 00 51               sub        w12, w12, #0x30
  105e50dd4: 9f 25 00 71               cmp        w12, #0x9
  105e50dd8: 48 08 00 54               b.hi       0x105e50ee0
  105e50ddc: 08 7d 0b 9b               mul        x8, x8, x11
  105e50de0: 08 41 2c 8b               add        x8, x8, w12, UXTW
  105e50de4: 29 05 00 f1               subs       x9, x9, #0x1
  105e50de8: 21 ff ff 54               b.ne       0x105e50dcc
  105e50dec: 38 00 00 14               b          0x105e50ecc
  105e50df0: 09 04 40 39               ldrb       w9, [x0, #0x1]
  105e50df4: 2a 05 01 51               sub        w10, w9, #0x41
  105e50df8: 5f 69 00 71               cmp        w10, #0x1a
  105e50dfc: 08 31 9f 1a               csel       w8, w8, wzr, cc
  105e50e00: 08 01 09 2a               orr        w8, w8, w9
  105e50e04: 1f bd 01 71               cmp        w8, #0x6f
  105e50e08: a1 f9 ff 54               b.ne       0x105e50d3c
  105e50e0c: 00 00 80 52               mov        w0, #0x0
  105e50e10: c0 03 5f d6               ret
  105e50e14: 0a 05 00 91               add        x10, x8, #0x1
  105e50e18: 3f 44 00 f1               cmp        x1, #0x11
  105e50e1c: a2 03 00 54               b.cs       0x105e50e90
  105e50e20: 08 00 80 d2               mov        x8, #0x0
  105e50e24: 49 05 00 b4               cbz        x9, 0x105e50ecc
  105e50e28: 4b 01 80 52               mov        w11, #0xa
  105e50e2c: 4c 15 40 38               ldrb       w12, [x10], #0x1
  105e50e30: 8c c1 00 51               sub        w12, w12, #0x30
  105e50e34: 9f 25 00 71               cmp        w12, #0x9
  105e50e38: 48 05 00 54               b.hi       0x105e50ee0
  105e50e3c: 08 7d 0b 9b               mul        x8, x8, x11
  105e50e40: 08 41 2c cb               sub        x8, x8, w12, UXTW
  105e50e44: 29 05 00 d1               sub        x9, x9, #0x1
  105e50e48: 29 ff ff b5               cbnz       x9, 0x105e50e2c
  105e50e4c: 20 00 00 14               b          0x105e50ecc
  105e50e50: 08 00 80 d2               mov        x8, #0x0
  105e50e54: 4b 01 80 52               mov        w11, #0xa
  105e50e58: 0c 7d 4b 9b               smulh      x12, x8, x11
  105e50e5c: 08 09 08 8b               add        x8, x8, x8, LSL #0x2
  105e50e60: 08 f9 7f d3               lsl        x8, x8, #0x1
  105e50e64: 9f fd 88 eb               cmp        x12, x8, ASR #0x3f
  105e50e68: c1 03 00 54               b.ne       0x105e50ee0
  105e50e6c: 4c 15 40 38               ldrb       w12, [x10], #0x1
  105e50e70: 8c c1 00 51               sub        w12, w12, #0x30
  105e50e74: 9f 25 00 71               cmp        w12, #0x9
  105e50e78: 48 03 00 54               b.hi       0x105e50ee0
  105e50e7c: 08 41 2c ab               adds       x8, x8, w12, UXTW
  105e50e80: 06 03 00 54               b.vs       0x105e50ee0
  105e50e84: 29 05 00 d1               sub        x9, x9, #0x1
  105e50e88: 89 fe ff b5               cbnz       x9, 0x105e50e58
  105e50e8c: 10 00 00 14               b          0x105e50ecc
  105e50e90: 08 00 80 d2               mov        x8, #0x0
  105e50e94: 4b 01 80 52               mov        w11, #0xa
  105e50e98: 0c 7d 4b 9b               smulh      x12, x8, x11
  105e50e9c: 08 09 08 8b               add        x8, x8, x8, LSL #0x2
  105e50ea0: 08 f9 7f d3               lsl        x8, x8, #0x1
  105e50ea4: 9f fd 88 eb               cmp        x12, x8, ASR #0x3f
  105e50ea8: c1 01 00 54               b.ne       0x105e50ee0
  105e50eac: 4c 15 40 38               ldrb       w12, [x10], #0x1
  105e50eb0: 8c c1 00 51               sub        w12, w12, #0x30
  105e50eb4: 9f 25 00 71               cmp        w12, #0x9
  105e50eb8: 48 01 00 54               b.hi       0x105e50ee0
  105e50ebc: 08 41 2c eb               subs       x8, x8, w12, UXTW
  105e50ec0: 06 01 00 54               b.vs       0x105e50ee0
  105e50ec4: 29 05 00 d1               sub        x9, x9, #0x1
  105e50ec8: 89 fe ff b5               cbnz       x9, 0x105e50e98
  105e50ecc: 1f 01 00 f1               cmp        x8, #0x0
  105e50ed0: e0 07 9f 1a               cset       w0, ne
  105e50ed4: fd 7b 42 a9               ldp        x29, x30, [sp, #0x20]
  105e50ed8: ff c3 00 91               add        sp, sp, #0x30
  105e50edc: c0 03 5f d6               ret
  105e50ee0: 40 00 80 52               mov        w0, #0x2
  105e50ee4: fd 7b 42 a9               ldp        x29, x30, [sp, #0x20]
  105e50ee8: ff c3 00 91               add        sp, sp, #0x30
  105e50eec: c0 03 5f d6               ret

; tracked_content_has_crlf @ 0x10611d81c, 548 bytes
  10611d81c: 41 01 00 b4               cbz        x1, 0x10611d844
  10611d820: 08 00 01 8b               add        x8, x0, x1
  10611d824: 3f 3c 00 f1               cmp        x1, #0xf
  10611d828: 28 01 00 54               b.hi       0x10611d84c
  10611d82c: e9 03 00 aa               mov        x9, x0
  10611d830: 2a 15 40 38               ldrb       w10, [x9], #0x1
  10611d834: 5f 35 00 71               cmp        w10, #0xd
  10611d838: 80 01 00 54               b.eq       0x10611d868
  10611d83c: 21 04 00 f1               subs       x1, x1, #0x1
  10611d840: 81 ff ff 54               b.ne       0x10611d830
  10611d844: 00 00 80 52               mov        w0, #0x0
  10611d848: c0 03 5f d6               ret
  10611d84c: 00 00 c0 3d               ldr        q0, [x0]
  10611d850: a1 e5 00 4f               movi       v1.16B, #0xd
  10611d854: 00 8c 21 6e               cmeq       v0.16B, v0.16B, v1.16B
  10611d858: 00 84 0c 0f               shrn       v0.8B, v0.8H, #0x4
  10611d85c: 09 00 66 9e               fmov       x9, d0
  10611d860: 3f e1 01 f2               tst        x9, #-0x7777777777777778
  10611d864: c0 08 00 54               b.eq       0x10611d97c
  10611d868: 0c 00 80 d2               mov        x12, #0x0
  10611d86c: 0a 00 80 d2               mov        x10, #0x0
  10611d870: 0b 00 80 d2               mov        x11, #0x0
  10611d874: 0d 00 80 d2               mov        x13, #0x0
  10611d878: 09 00 80 d2               mov        x9, #0x0
  10611d87c: 2e 00 80 52               mov        w14, #0x1
  10611d880: 0f e0 86 52               mov        w15, #0x3700
  10611d884: 0f 00 a1 72               movk       w15, #0x800, LSL #16
  10611d888: 05 00 00 14               b          0x10611d89c
  10611d88c: 4a 05 00 91               add        x10, x10, #0x1
  10611d890: f0 0f 80 52               mov        w16, #0x7f
  10611d894: 1f 00 08 eb               cmp        x0, x8
  10611d898: a0 05 00 54               b.eq       0x10611d94c
  10611d89c: 10 14 40 38               ldrb       w16, [x0], #0x1
  10611d8a0: 1f 2a 00 71               cmp        w16, #0xa
  10611d8a4: 80 ff ff 54               b.eq       0x10611d894
  10611d8a8: 1f fe 01 71               cmp        w16, #0x7f
  10611d8ac: 00 ff ff 54               b.eq       0x10611d88c
  10611d8b0: 1f 36 00 71               cmp        w16, #0xd
  10611d8b4: 41 02 00 54               b.ne       0x10611d8fc
  10611d8b8: 1f 00 08 eb               cmp        x0, x8
  10611d8bc: 00 04 00 54               b.eq       0x10611d93c
  10611d8c0: f1 03 00 aa               mov        x17, x0
  10611d8c4: 30 16 40 38               ldrb       w16, [x17], #0x1
  10611d8c8: 1f 2a 00 71               cmp        w16, #0xa
  10611d8cc: a0 02 00 54               b.eq       0x10611d920
  10611d8d0: 1f 36 00 71               cmp        w16, #0xd
  10611d8d4: c1 00 00 54               b.ne       0x10611d8ec
  10611d8d8: 8c 05 00 91               add        x12, x12, #0x1
  10611d8dc: e0 03 11 aa               mov        x0, x17
  10611d8e0: 3f 02 08 eb               cmp        x17, x8
  10611d8e4: 01 ff ff 54               b.ne       0x10611d8c4
  10611d8e8: 15 00 00 14               b          0x10611d93c
  10611d8ec: 00 04 00 91               add        x0, x0, #0x1
  10611d8f0: 8c 05 00 91               add        x12, x12, #0x1
  10611d8f4: 1f fe 01 71               cmp        w16, #0x7f
  10611d8f8: a0 fc ff 54               b.eq       0x10611d88c
  10611d8fc: 1f 82 00 71               cmp        w16, #0x20
  10611d900: c2 00 00 54               b.cs       0x10611d918
  10611d904: 1f 6e 00 71               cmp        w16, #0x1b
  10611d908: 68 01 00 54               b.hi       0x10611d934
  10611d90c: d1 21 d0 1a               lsl        w17, w14, w16
  10611d910: 3f 02 0f 6a               tst        w17, w15
  10611d914: c0 00 00 54               b.eq       0x10611d92c
  10611d918: 6b 05 00 91               add        x11, x11, #0x1
  10611d91c: de ff ff 17               b          0x10611d894
  10611d920: 29 05 00 91               add        x9, x9, #0x1
  10611d924: 00 04 00 91               add        x0, x0, #0x1
  10611d928: db ff ff 17               b          0x10611d894
  10611d92c: 50 00 00 35               cbnz       w16, 0x10611d934
  10611d930: ad 05 00 91               add        x13, x13, #0x1
  10611d934: 4a 05 00 91               add        x10, x10, #0x1
  10611d938: d7 ff ff 17               b          0x10611d894
  10611d93c: 8c 05 00 91               add        x12, x12, #0x1
  10611d940: 00 00 80 52               mov        w0, #0x0
  10611d944: ec 00 00 b4               cbz        x12, 0x10611d960
  10611d948: c0 ff ff 17               b          0x10611d848
  10611d94c: 1f 6a 00 71               cmp        w16, #0x1a
  10611d950: e8 17 9f 1a               cset       w8, eq
  10611d954: 4a 01 08 cb               sub        x10, x10, x8
  10611d958: 00 00 80 52               mov        w0, #0x0
  10611d95c: 6c f7 ff b5               cbnz       x12, 0x10611d848
  10611d960: 4d f7 ff b5               cbnz       x13, 0x10611d848
  10611d964: 68 fd 47 d3               lsr        x8, x11, #0x7
  10611d968: 1f 01 0a eb               cmp        x8, x10
  10611d96c: e3 f6 ff 54               b.cc       0x10611d848
  10611d970: 3f 01 00 f1               cmp        x9, #0x0
  10611d974: e0 07 9f 1a               cset       w0, ne
  10611d978: c0 03 5f d6               ret
  10611d97c: 09 0c 40 92               and        x9, x0, #0xf
  10611d980: 0a 02 80 52               mov        w10, #0x10
  10611d984: 4a 01 09 cb               sub        x10, x10, x9
  10611d988: 09 00 0a 8b               add        x9, x0, x10
  10611d98c: 2b 00 01 f1               subs       x11, x1, #0x40
  10611d990: c3 02 00 54               b.cc       0x10611d9e8
  10611d994: 5f 01 0b eb               cmp        x10, x11
  10611d998: 88 02 00 54               b.hi       0x10611d9e8
  10611d99c: 0a 01 01 d1               sub        x10, x8, #0x40
  10611d9a0: a0 e5 00 4f               movi       v0.16B, #0xd
  10611d9a4: 21 09 40 ad               ldp        q1, q2, [x9]
  10611d9a8: 23 11 41 ad               ldp        q3, q4, [x9, #0x20]
  10611d9ac: 21 8c 20 6e               cmeq       v1.16B, v1.16B, v0.16B
  10611d9b0: 42 8c 20 6e               cmeq       v2.16B, v2.16B, v0.16B
  10611d9b4: 63 8c 20 6e               cmeq       v3.16B, v3.16B, v0.16B
  10611d9b8: 84 8c 20 6e               cmeq       v4.16B, v4.16B, v0.16B
  10611d9bc: 41 1c a1 4e               orr        v1.16B, v2.16B, v1.16B
  10611d9c0: 21 1c a3 4e               orr        v1.16B, v1.16B, v3.16B
  10611d9c4: 81 1c a1 4e               orr        v1.16B, v4.16B, v1.16B
  10611d9c8: 21 54 0f 4f               shl        v1.16B, v1.16B, 0x7
  10611d9cc: 21 a8 20 4e               cmlt       v1.16B, v1.16B, #0
  10611d9d0: 21 a4 21 6e               umaxp      v1.16B, v1.16B, v1.16B
  10611d9d4: 2b 00 66 9e               fmov       x11, d1
  10611d9d8: 8b f4 ff b5               cbnz       x11, 0x10611d868
  10611d9dc: 29 01 01 91               add        x9, x9, #0x40
  10611d9e0: 3f 01 0a eb               cmp        x9, x10
  10611d9e4: 09 fe ff 54               b.ls       0x10611d9a4
  10611d9e8: 0a 41 00 d1               sub        x10, x8, #0x10
  10611d9ec: 3f 01 0a eb               cmp        x9, x10
  10611d9f0: 48 01 00 54               b.hi       0x10611da18
  10611d9f4: a0 e5 00 4f               movi       v0.16B, #0xd
  10611d9f8: 21 05 c1 3c               ldr        q1, [x9], #0x10
  10611d9fc: 21 8c 20 6e               cmeq       v1.16B, v1.16B, v0.16B
  10611da00: 21 84 0c 0f               shrn       v1.8B, v1.8H, #0x4
  10611da04: 2b 00 66 9e               fmov       x11, d1
  10611da08: 7f e1 01 f2               tst        x11, #-0x7777777777777778
  10611da0c: e1 f2 ff 54               b.ne       0x10611d868
  10611da10: 3f 01 0a eb               cmp        x9, x10
  10611da14: 29 ff ff 54               b.ls       0x10611d9f8
  10611da18: 3f 01 08 eb               cmp        x9, x8
  10611da1c: 42 f1 ff 54               b.cs       0x10611d844
  10611da20: 00 01 df 3c               ldur       q0, [x8, #-0x10]
  10611da24: a1 e5 00 4f               movi       v1.16B, #0xd
  10611da28: 00 8c 21 6e               cmeq       v0.16B, v0.16B, v1.16B
  10611da2c: 00 84 0c 0f               shrn       v0.8B, v0.8H, #0x4
  10611da30: 09 00 66 9e               fmov       x9, d0
  10611da34: 3f e1 01 f2               tst        x9, #-0x7777777777777778
  10611da38: 81 f1 ff 54               b.ne       0x10611d868
  10611da3c: 82 ff ff 17               b          0x10611d844

; Point::decode_versioned @ 0x1061cce90, 532 bytes
  1061cce90: ff 83 03 d1               sub        sp, sp, #0xe0
  1061cce94: f8 5f 0a a9               stp        x24, x23, [sp, #0xa0]
  1061cce98: f6 57 0b a9               stp        x22, x21, [sp, #0xb0]
  1061cce9c: f4 4f 0c a9               stp        x20, x19, [sp, #0xc0]
  1061ccea0: fd 7b 0d a9               stp        x29, x30, [sp, #0xd0]
  1061ccea4: fd 43 03 91               add        x29, sp, #0xd0
  1061ccea8: f5 03 01 aa               mov        x21, x1
  1061cceac: f4 03 00 aa               mov        x20, x0
  1061cceb0: f3 03 08 aa               mov        x19, x8
  1061cceb4: e8 43 01 91               add        x8, sp, #0x50
  1061cceb8: 07 4a ef 97               bl         0x105d9f6d4
  1061ccebc: e8 43 41 39               ldrb       w8, [sp, #0x50]
  1061ccec0: 1f fd 03 71               cmp        w8, #0xff
  1061ccec4: e1 07 00 54               b.ne       0x1061ccfc0
  1061ccec8: f6 57 40 b9               ldr        w22, [sp, #0x54]
  1061ccecc: 36 09 00 34               cbz        w22, 0x1061ccff0
  1061cced0: b8 02 40 39               ldrb       w24, [x21]
  1061cced4: 1f 07 00 71               cmp        w24, #0x1
  1061cced8: 41 01 00 54               b.ne       0x1061ccf00
  1061ccedc: a0 12 c0 3c               ldur       q0, [x21, #0x1]
  1061ccee0: a0 03 9a 3c               stur       q0, [x29, #-0x60]
  1061ccee4: e8 3b 00 91               add        x8, sp, #0xe
  1061ccee8: 08 05 00 91               add        x8, x8, #0x1
  1061cceec: a0 83 01 d1               sub        x0, x29, #0x60
  1061ccef0: 01 00 80 52               mov        w1, #0x0
  1061ccef4: 93 86 11 94               bl         0x10662e940
  1061ccef8: 28 00 80 52               mov        w8, #0x1
  1061ccefc: 02 00 00 14               b          0x1061ccf04
  1061ccf00: 08 00 80 52               mov        w8, #0x0
  1061ccf04: e8 3b 00 39               strb       w8, [sp, #0xe]
  1061ccf08: e8 c3 00 91               add        x8, sp, #0x30
  1061ccf0c: e1 3b 00 91               add        x1, sp, #0xe
  1061ccf10: e0 03 14 aa               mov        x0, x20
  1061ccf14: 47 82 ef 97               bl         0x105dad830
  1061ccf18: e8 33 40 b9               ldr        w8, [sp, #0x30]
  1061ccf1c: 1f 05 00 71               cmp        w8, #0x1
  1061ccf20: c0 06 00 54               b.eq       0x1061ccff8
  1061ccf24: df 06 00 71               cmp        w22, #0x1
  1061ccf28: 00 08 00 54               b.eq       0x1061cd028
  1061ccf2c: f7 37 40 b9               ldr        w23, [sp, #0x34]
  1061ccf30: 58 01 00 34               cbz        w24, 0x1061ccf58
  1061ccf34: a0 12 c0 3c               ldur       q0, [x21, #0x1]
  1061ccf38: a0 03 9a 3c               stur       q0, [x29, #-0x60]
  1061ccf3c: e8 7f 00 91               add        x8, sp, #0x1f
  1061ccf40: 35 00 80 52               mov        w21, #0x1
  1061ccf44: 08 05 00 91               add        x8, x8, #0x1
  1061ccf48: a0 83 01 d1               sub        x0, x29, #0x60
  1061ccf4c: 21 00 80 52               mov        w1, #0x1
  1061ccf50: 7c 86 11 94               bl         0x10662e940
  1061ccf54: 02 00 00 14               b          0x1061ccf5c
  1061ccf58: 15 00 80 52               mov        w21, #0x0
  1061ccf5c: f5 7f 00 39               strb       w21, [sp, #0x1f]
  1061ccf60: e8 c3 00 91               add        x8, sp, #0x30
  1061ccf64: e1 7f 00 91               add        x1, sp, #0x1f
  1061ccf68: e0 03 14 aa               mov        x0, x20
  1061ccf6c: 31 82 ef 97               bl         0x105dad830
  1061ccf70: e8 33 40 b9               ldr        w8, [sp, #0x30]
  1061ccf74: 1f 05 00 71               cmp        w8, #0x1
  1061ccf78: c0 05 00 54               b.eq       0x1061cd030
  1061ccf7c: f5 37 40 b9               ldr        w21, [sp, #0x34]
  1061ccf80: df 0e 00 71               cmp        w22, #0x3
  1061ccf84: e3 00 00 54               b.cc       0x1061ccfa0
  1061ccf88: d6 0a 00 51               sub        w22, w22, #0x2
  1061ccf8c: e0 03 14 aa               mov        x0, x20
  1061ccf90: ac 00 ef 97               bl         0x105d8d240
  1061ccf94: 60 07 00 b5               cbnz       x0, 0x1061cd080
  1061ccf98: d6 06 00 71               subs       w22, w22, #0x1
  1061ccf9c: 81 ff ff 54               b.ne       0x1061ccf8c
  1061ccfa0: 77 d6 00 29               stp        w23, w21, [x19, #0x4]
  1061ccfa4: 7f 02 00 b9               str        wzr, [x19]
  1061ccfa8: fd 7b 4d a9               ldp        x29, x30, [sp, #0xd0]
  1061ccfac: f4 4f 4c a9               ldp        x20, x19, [sp, #0xc0]
  1061ccfb0: f6 57 4b a9               ldp        x22, x21, [sp, #0xb0]
  1061ccfb4: f8 5f 4a a9               ldp        x24, x23, [sp, #0xa0]
  1061ccfb8: ff 83 03 91               add        sp, sp, #0xe0
  1061ccfbc: c0 03 5f d6               ret
  1061ccfc0: e9 13 45 78               ldurh      w9, [sp, #0x51]
  1061ccfc4: a9 13 1a 78               sturh      w9, [x29, #-0x5f]
  1061ccfc8: e9 4f 41 39               ldrb       w9, [sp, #0x53]
  1061ccfcc: a9 33 1a 38               sturb      w9, [x29, #-0x5d]
  1061ccfd0: e9 57 40 b9               ldr        w9, [sp, #0x54]
  1061ccfd4: ea 2f 40 f9               ldr        x10, [sp, #0x58]
  1061ccfd8: a8 03 1a 38               sturb      w8, [x29, #-0x60]
  1061ccfdc: a9 43 1a b8               stur       w9, [x29, #-0x5c]
  1061ccfe0: aa 83 1a f8               stur       x10, [x29, #-0x58]
  1061ccfe4: a0 83 01 d1               sub        x0, x29, #0x60
  1061ccfe8: 8c 13 36 94               bl         0x106f51e18
  1061ccfec: 25 00 00 14               b          0x1061cd080
  1061ccff0: 9a 7b 36 94               bl         0x106f6be58
  1061ccff4: 23 00 00 14               b          0x1061cd080
  1061ccff8: f4 1f 40 f9               ldr        x20, [sp, #0x38]
  1061ccffc: 48 80 01 90               adrp       x8, 0x1091d4000
  1061cd000: 08 cd 0e 91               add        x8, x8, #0x3b3
  1061cd004: a9 02 80 52               mov        w9, #0x15
  1061cd008: e8 27 04 a9               stp        x8, x9, [sp, #0x40]
  1061cd00c: e8 03 01 91               add        x8, sp, #0x40
  1061cd010: 89 09 00 d0               adrp       x9, 0x1062ff000
  1061cd014: 29 31 21 91               add        x9, x9, #0x84c
  1061cd018: a8 27 3a a9               stp        x8, x9, [x29, #-0x60]
  1061cd01c: 20 93 01 f0               adrp       x0, 0x109434000
  1061cd020: 00 90 08 91               add        x0, x0, #0x224
  1061cd024: 0e 00 00 14               b          0x1061cd05c
  1061cd028: a5 7b 36 94               bl         0x106f6bebc
  1061cd02c: 15 00 00 14               b          0x1061cd080
  1061cd030: f4 1f 40 f9               ldr        x20, [sp, #0x38]
  1061cd034: 28 80 01 f0               adrp       x8, 0x1091d4000
  1061cd038: 08 cd 0e 91               add        x8, x8, #0x3b3
  1061cd03c: a9 02 80 52               mov        w9, #0x15
  1061cd040: e8 27 04 a9               stp        x8, x9, [sp, #0x40]
  1061cd044: e8 03 01 91               add        x8, sp, #0x40
  1061cd048: 89 09 00 d0               adrp       x9, 0x1062ff000
  1061cd04c: 29 31 21 91               add        x9, x9, #0x84c
  1061cd050: a8 27 3a a9               stp        x8, x9, [x29, #-0x60]
  1061cd054: 20 93 01 f0               adrp       x0, 0x109434000
  1061cd058: 00 b8 07 91               add        x0, x0, #0x1ee
  1061cd05c: e8 43 01 91               add        x8, sp, #0x50
  1061cd060: a1 83 01 d1               sub        x1, x29, #0x60
  1061cd064: 09 78 2d 94               bl         0x106d2b088
  1061cd068: f4 37 00 f9               str        x20, [sp, #0x68]
  1061cd06c: 08 00 80 92               mov        x8, #-0x1
  1061cd070: a8 03 1a f8               stur       x8, [x29, #-0x60]
  1061cd074: e0 43 01 91               add        x0, sp, #0x50
  1061cd078: a1 83 01 d1               sub        x1, x29, #0x60
  1061cd07c: 75 08 36 94               bl         0x106f4f250
  1061cd080: 60 06 00 f9               str        x0, [x19, #0x8]
  1061cd084: 28 00 80 52               mov        w8, #0x1
  1061cd088: 68 02 00 b9               str        w8, [x19]
  1061cd08c: fd 7b 4d a9               ldp        x29, x30, [sp, #0xd0]
  1061cd090: f4 4f 4c a9               ldp        x20, x19, [sp, #0xc0]
  1061cd094: f6 57 4b a9               ldp        x22, x21, [sp, #0xb0]
  1061cd098: f8 5f 4a a9               ldp        x24, x23, [sp, #0xa0]
  1061cd09c: ff 83 03 91               add        sp, sp, #0xe0
  1061cd0a0: c0 03 5f d6               ret

__RINvXsg_NtCs3D23YHuNlAj_7deltadb5pointNtB6_5PointNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_:  ; 0x1061cd0a4
; arg:   param_1 (unsigned int *)
; arg:   param_2 (long *)
; stack: v1 @ [stack-0x30] (long)
; stack: v3 @ [stack-0x28] (unsigned long)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)

; Point::encode_versioned @ 0x1061cd0a4, 184 bytes
  1061cd0a4: ff c3 00 d1               sub        sp, sp, #0x30
  1061cd0a8: f4 4f 01 a9               stp        x20, x19, [sp, #0x10]
  1061cd0ac: fd 7b 02 a9               stp        x29, x30, [sp, #0x20]
  1061cd0b0: fd 83 00 91               add        x29, sp, #0x20
  1061cd0b4: f3 03 01 aa               mov        x19, x1
  1061cd0b8: f4 03 00 aa               mov        x20, x0
  1061cd0bc: 21 08 40 f9               ldr        x1, [x1, #0x10]
  1061cd0c0: 68 02 40 f9               ldr        x8, [x19]
  1061cd0c4: 1f 01 01 eb               cmp        x8, x1
  1061cd0c8: c0 03 00 54               b.eq       0x1061cd140
  1061cd0cc: 68 06 40 f9               ldr        x8, [x19, #0x8]
  1061cd0d0: 49 12 80 52               mov        w9, #0x92
  1061cd0d4: 09 69 21 38               strb       w9, [x8, x1, LSL ]
  1061cd0d8: 28 04 00 91               add        x8, x1, #0x1
  1061cd0dc: 68 0a 00 f9               str        x8, [x19, #0x10]
  1061cd0e0: 81 02 40 b9               ldr        w1, [x20]
  1061cd0e4: e8 03 00 91               mov        x8, sp
  1061cd0e8: e0 03 13 aa               mov        x0, x19
  1061cd0ec: 3c 39 04 94               bl         0x1062db5dc
  1061cd0f0: e0 03 40 f9               ldr        x0, [sp]
  1061cd0f4: 1f 08 00 f1               cmp        x0, #0x2
  1061cd0f8: a1 01 00 54               b.ne       0x1061cd12c
  1061cd0fc: 81 06 40 b9               ldr        w1, [x20, #0x4]
  1061cd100: e8 03 00 91               mov        x8, sp
  1061cd104: e0 03 13 aa               mov        x0, x19
  1061cd108: 35 39 04 94               bl         0x1062db5dc
  1061cd10c: e0 03 40 f9               ldr        x0, [sp]
  1061cd110: 1f 08 00 f1               cmp        x0, #0x2
  1061cd114: c1 00 00 54               b.ne       0x1061cd12c
  1061cd118: 00 00 80 d2               mov        x0, #0x0
  1061cd11c: fd 7b 42 a9               ldp        x29, x30, [sp, #0x20]
  1061cd120: f4 4f 41 a9               ldp        x20, x19, [sp, #0x10]
  1061cd124: ff c3 00 91               add        sp, sp, #0x30
  1061cd128: c0 03 5f d6               ret
  1061cd12c: e1 07 40 f9               ldr        x1, [sp, #0x8]
  1061cd130: fd 7b 42 a9               ldp        x29, x30, [sp, #0x20]
  1061cd134: f4 4f 41 a9               ldp        x20, x19, [sp, #0x10]
  1061cd138: ff c3 00 91               add        sp, sp, #0x30
  1061cd13c: 53 13 36 14               b          0x106f51e88
  1061cd140: e0 03 13 aa               mov        x0, x19
  1061cd144: 22 00 80 52               mov        w2, #0x1
  1061cd148: 23 00 80 52               mov        w3, #0x1
  1061cd14c: 24 00 80 52               mov        w4, #0x1
  1061cd150: 2c 7a 36 94               bl         0x106f6ba00
  1061cd154: 61 0a 40 f9               ldr        x1, [x19, #0x10]
  1061cd158: dd ff ff 17               b          0x1061cd0cc

; read_link_varint @ 0x1061d1590, 448 bytes
  1061d1590: fd 7b bf a9               stp        x29, x30, [sp, #-0x10]!
  1061d1594: fd 03 00 91               mov        x29, sp
  1061d1598: 08 04 40 f9               ldr        x8, [x0, #0x8]
  1061d159c: a8 0b 00 b4               cbz        x8, 0x1061d1710
  1061d15a0: 09 00 40 f9               ldr        x9, [x0]
  1061d15a4: 0a 05 00 d1               sub        x10, x8, #0x1
  1061d15a8: eb 03 09 aa               mov        x11, x9
  1061d15ac: 6c 15 40 38               ldrb       w12, [x11], #0x1
  1061d15b0: 0b 28 00 a9               stp        x11, x10, [x0]
  1061d15b4: 81 19 40 92               and        x1, x12, #0x7f
  1061d15b8: 4c 08 38 36               tbz        w12, #0x7, 0x1061d16c0
  1061d15bc: aa 0a 00 b4               cbz        x10, 0x1061d1710
  1061d15c0: 2a 09 00 91               add        x10, x9, #0x2
  1061d15c4: 0b 09 00 d1               sub        x11, x8, #0x2
  1061d15c8: 0a 2c 00 a9               stp        x10, x11, [x0]
  1061d15cc: 2a 05 40 39               ldrb       w10, [x9, #0x1]
  1061d15d0: 41 19 79 b3               bfm        x1, x10, #0x39, #0x6
  1061d15d4: 4a 07 38 36               tbz        w10, #0x7, 0x1061d16bc
  1061d15d8: cb 09 00 b4               cbz        x11, 0x1061d1710
  1061d15dc: 2a 0d 00 91               add        x10, x9, #0x3
  1061d15e0: 0b 0d 00 d1               sub        x11, x8, #0x3
  1061d15e4: 0a 2c 00 a9               stp        x10, x11, [x0]
  1061d15e8: 2c 09 40 39               ldrb       w12, [x9, #0x2]
  1061d15ec: 81 19 72 b3               bfm        x1, x12, #0x32, #0x6
  1061d15f0: ea 03 0c aa               mov        x10, x12
  1061d15f4: 4c 06 38 36               tbz        w12, #0x7, 0x1061d16bc
  1061d15f8: cb 08 00 b4               cbz        x11, 0x1061d1710
  1061d15fc: 2a 11 00 91               add        x10, x9, #0x4
  1061d1600: 0b 11 00 d1               sub        x11, x8, #0x4
  1061d1604: 0a 2c 00 a9               stp        x10, x11, [x0]
  1061d1608: 2c 0d 40 39               ldrb       w12, [x9, #0x3]
  1061d160c: 81 19 6b b3               bfm        x1, x12, #0x2b, #0x6
  1061d1610: ea 03 0c aa               mov        x10, x12
  1061d1614: 4c 05 38 36               tbz        w12, #0x7, 0x1061d16bc
  1061d1618: cb 07 00 b4               cbz        x11, 0x1061d1710
  1061d161c: 2a 15 00 91               add        x10, x9, #0x5
  1061d1620: 0b 15 00 d1               sub        x11, x8, #0x5
  1061d1624: 0a 2c 00 a9               stp        x10, x11, [x0]
  1061d1628: 2c 11 40 39               ldrb       w12, [x9, #0x4]
  1061d162c: 81 19 64 b3               bfm        x1, x12, #0x24, #0x6
  1061d1630: ea 03 0c aa               mov        x10, x12
  1061d1634: 4c 04 38 36               tbz        w12, #0x7, 0x1061d16bc
  1061d1638: cb 06 00 b4               cbz        x11, 0x1061d1710
  1061d163c: 2b 19 00 91               add        x11, x9, #0x6
  1061d1640: 0a 19 00 d1               sub        x10, x8, #0x6
  1061d1644: 0b 28 00 a9               stp        x11, x10, [x0]
  1061d1648: 2b 15 c0 39               ldrsb      w11, [x9, #0x5]
  1061d164c: 6c 19 00 12               and        w12, w11, #0x7f
  1061d1650: 21 8c 0c aa               orr        x1, x1, x12, LSL #0x23
  1061d1654: 2b 03 f8 36               tbz        w11, #0x1f, 0x1061d16b8
  1061d1658: ca 05 00 b4               cbz        x10, 0x1061d1710
  1061d165c: 2b 1d 00 91               add        x11, x9, #0x7
  1061d1660: 0a 1d 00 d1               sub        x10, x8, #0x7
  1061d1664: 0b 28 00 a9               stp        x11, x10, [x0]
  1061d1668: 2b 19 c0 39               ldrsb      w11, [x9, #0x6]
  1061d166c: 6c 19 00 12               and        w12, w11, #0x7f
  1061d1670: 21 a8 0c aa               orr        x1, x1, x12, LSL #0x2a
  1061d1674: 2b 02 f8 36               tbz        w11, #0x1f, 0x1061d16b8
  1061d1678: ca 04 00 b4               cbz        x10, 0x1061d1710
  1061d167c: 2b 21 00 91               add        x11, x9, #0x8
  1061d1680: 0a 21 00 d1               sub        x10, x8, #0x8
  1061d1684: 0b 28 00 a9               stp        x11, x10, [x0]
  1061d1688: 2b 1d c0 39               ldrsb      w11, [x9, #0x7]
  1061d168c: 6c 19 00 12               and        w12, w11, #0x7f
  1061d1690: 21 c4 0c aa               orr        x1, x1, x12, LSL #0x31
  1061d1694: 2b 01 f8 36               tbz        w11, #0x1f, 0x1061d16b8
  1061d1698: ca 03 00 b4               cbz        x10, 0x1061d1710
  1061d169c: 2b 25 00 91               add        x11, x9, #0x9
  1061d16a0: 0a 25 00 d1               sub        x10, x8, #0x9
  1061d16a4: 0b 28 00 a9               stp        x11, x10, [x0]
  1061d16a8: 2b 21 c0 39               ldrsb      w11, [x9, #0x8]
  1061d16ac: 6c 19 00 12               and        w12, w11, #0x7f
  1061d16b0: 21 e0 0c aa               orr        x1, x1, x12, LSL #0x38
  1061d16b4: cb 00 f8 37               tbnz       w11, #0x1f, 0x1061d16cc
  1061d16b8: 6a 1d 00 12               and        w10, w11, #0xff
  1061d16bc: aa 01 00 34               cbz        w10, 0x1061d16f0
  1061d16c0: 00 00 80 d2               mov        x0, #0x0
  1061d16c4: fd 7b c1 a8               ldp        x29, x30, [sp], #0x10
  1061d16c8: c0 03 5f d6               ret
  1061d16cc: 2a 02 00 b4               cbz        x10, 0x1061d1710
  1061d16d0: 2a 29 00 91               add        x10, x9, #0xa
  1061d16d4: 08 29 00 d1               sub        x8, x8, #0xa
  1061d16d8: 0a 20 00 a9               stp        x10, x8, [x0]
  1061d16dc: 2a 25 40 39               ldrb       w10, [x9, #0x9]
  1061d16e0: 5f 05 00 71               cmp        w10, #0x1
  1061d16e4: 68 02 00 54               b.hi       0x1061d1730
  1061d16e8: 21 fc 0a aa               orr        x1, x1, x10, LSL #0x3f
  1061d16ec: aa fe ff 35               cbnz       w10, 0x1061d16c0
  1061d16f0: 20 82 01 d0               adrp       x0, 0x109217000
  1061d16f4: 00 90 17 91               add        x0, x0, #0x5e4
  1061d16f8: 01 03 80 52               mov        w1, #0x18
  1061d16fc: 5d f6 35 94               bl         0x106f4f070
  1061d1700: e1 03 00 aa               mov        x1, x0
  1061d1704: 20 00 80 52               mov        w0, #0x1
  1061d1708: fd 7b c1 a8               ldp        x29, x30, [sp], #0x10
  1061d170c: c0 03 5f d6               ret
  1061d1710: 20 82 01 b0               adrp       x0, 0x109216000
  1061d1714: 00 38 3a 91               add        x0, x0, #0xe8e
  1061d1718: e1 02 80 52               mov        w1, #0x17
  1061d171c: 55 f6 35 94               bl         0x106f4f070
  1061d1720: e1 03 00 aa               mov        x1, x0
  1061d1724: 20 00 80 52               mov        w0, #0x1
  1061d1728: fd 7b c1 a8               ldp        x29, x30, [sp], #0x10
  1061d172c: c0 03 5f d6               ret
  1061d1730: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1734: 00 40 17 91               add        x0, x0, #0x5d0
  1061d1738: 81 02 80 52               mov        w1, #0x14
  1061d173c: 4d f6 35 94               bl         0x106f4f070
  1061d1740: e1 03 00 aa               mov        x1, x0
  1061d1744: 20 00 80 52               mov        w0, #0x1
  1061d1748: fd 7b c1 a8               ldp        x29, x30, [sp], #0x10
  1061d174c: c0 03 5f d6               ret

__RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor19write_link_fragment:  ; 0x1061d1750
; arg:   param_1 (struct_1 *)
; arg:   param_2 (unsigned long)
; arg:   param_3 (long *)
; stack: local_40 @ [stack-0x40] (undefined8)
; stack: local_38 @ [stack-0x38] (undefined8)
; stack: local_30 @ [stack-0x30] (undefined8)
; stack: local_28 @ [stack-0x28] (undefined8)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)

; write_link_fragment @ 0x1061d1750, 444 bytes
  1061d1750: 08 00 40 39               ldrb       w8, [x0]
  1061d1754: 1f 09 00 71               cmp        w8, #0x2
  1061d1758: e1 09 00 54               b.ne       0x1061d1894
  1061d175c: f8 5f bc a9               stp        x24, x23, [sp, #-0x40]!
  1061d1760: f6 57 01 a9               stp        x22, x21, [sp, #0x10]
  1061d1764: f4 4f 02 a9               stp        x20, x19, [sp, #0x20]
  1061d1768: fd 7b 03 a9               stp        x29, x30, [sp, #0x30]
  1061d176c: fd c3 00 91               add        x29, sp, #0x30
  1061d1770: f3 03 02 aa               mov        x19, x2
  1061d1774: f4 03 00 aa               mov        x20, x0
  1061d1778: 15 2c 40 f9               ldr        x21, [x0, #0x58]
  1061d177c: e1 02 00 37               tbnz       w1, #0x0, 0x1061d17d8
  1061d1780: 89 82 41 39               ldrb       w9, [x20, #0x60]
  1061d1784: 61 0a 40 f9               ldr        x1, [x19, #0x10]
  1061d1788: 68 02 40 f9               ldr        x8, [x19]
  1061d178c: 08 01 01 cb               sub        x8, x8, x1
  1061d1790: 09 01 00 36               tbz        w9, #0x0, 0x1061d17b0
  1061d1794: 1f 3d 00 f1               cmp        x8, #0xf
  1061d1798: e9 09 00 54               b.ls       0x1061d18d4
  1061d179c: 68 06 40 f9               ldr        x8, [x19, #0x8]
  1061d17a0: 80 12 c6 3c               ldur       q0, [x20, #0x61]
  1061d17a4: 00 69 a1 3c               str        q0, [x8, x1]
  1061d17a8: 28 40 00 91               add        x8, x1, #0x10
  1061d17ac: 0a 00 00 14               b          0x1061d17d4
  1061d17b0: 1f 4d 00 f1               cmp        x8, #0x13
  1061d17b4: e9 09 00 54               b.ls       0x1061d18f0
  1061d17b8: 68 06 40 f9               ldr        x8, [x19, #0x8]
  1061d17bc: 08 01 01 8b               add        x8, x8, x1
  1061d17c0: 80 12 c6 3c               ldur       q0, [x20, #0x61]
  1061d17c4: 00 01 80 3d               str        q0, [x8]
  1061d17c8: 89 12 47 b8               ldur       w9, [x20, #0x71]
  1061d17cc: 09 11 00 b9               str        w9, [x8, #0x10]
  1061d17d0: 28 50 00 91               add        x8, x1, #0x14
  1061d17d4: 68 0a 00 f9               str        x8, [x19, #0x10]
  1061d17d8: bf fe 01 f1               cmp        x21, #0x7f
  1061d17dc: 69 02 00 54               b.ls       0x1061d1828
  1061d17e0: 76 0a 40 f9               ldr        x22, [x19, #0x10]
  1061d17e4: f7 03 15 aa               mov        x23, x21
  1061d17e8: 0a 00 00 14               b          0x1061d1810
  1061d17ec: e8 62 19 32               orr        w8, w23, #0xffffff80
  1061d17f0: 69 06 40 f9               ldr        x9, [x19, #0x8]
  1061d17f4: 28 69 36 38               strb       w8, [x9, x22, LSL ]
  1061d17f8: d6 06 00 91               add        x22, x22, #0x1
  1061d17fc: 76 0a 00 f9               str        x22, [x19, #0x10]
  1061d1800: f5 fe 47 d3               lsr        x21, x23, #0x7
  1061d1804: e8 fe 4e d3               lsr        x8, x23, #0xe
  1061d1808: f7 03 15 aa               mov        x23, x21
  1061d180c: 08 01 00 b4               cbz        x8, 0x1061d182c
  1061d1810: 68 02 40 f9               ldr        x8, [x19]
  1061d1814: df 02 08 eb               cmp        x22, x8
  1061d1818: a1 fe ff 54               b.ne       0x1061d17ec
  1061d181c: e0 03 13 aa               mov        x0, x19
  1061d1820: 62 47 38 94               bl         0x106fe35a8
  1061d1824: f2 ff ff 17               b          0x1061d17ec
  1061d1828: 76 0a 40 f9               ldr        x22, [x19, #0x10]
  1061d182c: 68 02 40 f9               ldr        x8, [x19]
  1061d1830: df 02 08 eb               cmp        x22, x8
  1061d1834: 61 00 00 54               b.ne       0x1061d1840
  1061d1838: e0 03 13 aa               mov        x0, x19
  1061d183c: 5b 47 38 94               bl         0x106fe35a8
  1061d1840: 68 06 40 f9               ldr        x8, [x19, #0x8]
  1061d1844: 15 69 36 38               strb       w21, [x8, x22, LSL ]
  1061d1848: d5 06 00 91               add        x21, x22, #0x1
  1061d184c: 75 0a 00 f9               str        x21, [x19, #0x10]
  1061d1850: 94 2a 40 f9               ldr        x20, [x20, #0x50]
  1061d1854: 9f 02 02 f1               cmp        x20, #0x80
  1061d1858: 22 03 00 54               b.cs       0x1061d18bc
  1061d185c: f6 03 14 aa               mov        x22, x20
  1061d1860: 68 02 40 f9               ldr        x8, [x19]
  1061d1864: bf 02 08 eb               cmp        x21, x8
  1061d1868: 61 00 00 54               b.ne       0x1061d1874
  1061d186c: e0 03 13 aa               mov        x0, x19
  1061d1870: 4e 47 38 94               bl         0x106fe35a8
  1061d1874: 68 06 40 f9               ldr        x8, [x19, #0x8]
  1061d1878: 16 69 35 38               strb       w22, [x8, x21, LSL ]
  1061d187c: a8 06 00 91               add        x8, x21, #0x1
  1061d1880: 68 0a 00 f9               str        x8, [x19, #0x10]
  1061d1884: fd 7b 43 a9               ldp        x29, x30, [sp, #0x30]
  1061d1888: f4 4f 42 a9               ldp        x20, x19, [sp, #0x20]
  1061d188c: f6 57 41 a9               ldp        x22, x21, [sp, #0x10]
  1061d1890: f8 5f c4 a8               ldp        x24, x23, [sp], #0x40
  1061d1894: c0 03 5f d6               ret
  1061d1898: 88 62 19 32               orr        w8, w20, #0xffffff80
  1061d189c: 69 06 40 f9               ldr        x9, [x19, #0x8]
  1061d18a0: 28 69 35 38               strb       w8, [x9, x21, LSL ]
  1061d18a4: b5 06 00 91               add        x21, x21, #0x1
  1061d18a8: 75 0a 00 f9               str        x21, [x19, #0x10]
  1061d18ac: 96 fe 47 d3               lsr        x22, x20, #0x7
  1061d18b0: 88 fe 4e d3               lsr        x8, x20, #0xe
  1061d18b4: f4 03 16 aa               mov        x20, x22
  1061d18b8: 48 fd ff b4               cbz        x8, 0x1061d1860
  1061d18bc: 68 02 40 f9               ldr        x8, [x19]
  1061d18c0: bf 02 08 eb               cmp        x21, x8
  1061d18c4: a1 fe ff 54               b.ne       0x1061d1898
  1061d18c8: e0 03 13 aa               mov        x0, x19
  1061d18cc: 37 47 38 94               bl         0x106fe35a8
  1061d18d0: f2 ff ff 17               b          0x1061d1898
  1061d18d4: e0 03 13 aa               mov        x0, x19
  1061d18d8: 02 02 80 52               mov        w2, #0x10
  1061d18dc: 23 00 80 52               mov        w3, #0x1
  1061d18e0: 24 00 80 52               mov        w4, #0x1
  1061d18e4: 47 68 36 94               bl         0x106f6ba00
  1061d18e8: 61 0a 40 f9               ldr        x1, [x19, #0x10]
  1061d18ec: ac ff ff 17               b          0x1061d179c
  1061d18f0: e0 03 13 aa               mov        x0, x19
  1061d18f4: 82 02 80 52               mov        w2, #0x14
  1061d18f8: 23 00 80 52               mov        w3, #0x1
  1061d18fc: 24 00 80 52               mov        w4, #0x1
  1061d1900: 40 68 36 94               bl         0x106f6ba00
  1061d1904: 61 0a 40 f9               ldr        x1, [x19, #0x10]
  1061d1908: ac ff ff 17               b          0x1061d17b8

__RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28decode_compact_link_location:  ; 0x1061d190c
; arg:   param_1 (struct_2 *)
; arg:   param_2 (unsigned char *)
; arg:   param_3 (long)
; arg:   param_4 (unsigned long)
; stack: v7 @ [stack-0x230] (unsigned char *)
; stack: v14 @ [stack-0x228] (long)
; stack: v15 @ [stack-0x220] (unsigned long)
; stack: v16 @ [stack-0x218] (unsigned long)
; stack: v17 @ [stack-0x210] (unsigned int)
; stack: v18 @ [stack-0x200] (undefined7)
; stack: v19 @ [stack-0x1f9] (unsigned int)
; stack: v20 @ [stack-0x1f0] (char[16])
; stack: v21 @ [stack-0x1e0] (unsigned int)
; stack: v22 @ [stack-0x1d0] (unsigned long)
; stack: v23 @ [stack-0x1c8] (unsigned long)
; stack: v24 @ [stack-0x1c0] (unsigned long)
; stack: v25 @ [stack-0x1b8] (unsigned long)
; stack: v26 @ [stack-0x1b0] (unsigned long)
; stack: v27 @ [stack-0x1a8] (unsigned long)
; stack: v28 @ [stack-0x1a0] (unsigned long)
; stack: v29 @ [stack-0x198] (unsigned long)
; stack: v30 @ [stack-0x190] (unsigned long)
; stack: v31 @ [stack-0x188] (unsigned long)
; stack: v32 @ [stack-0x178] (unsigned int)
; stack: v33 @ [stack-0x174] (undefined3)
; stack: v34 @ [stack-0x170] (unsigned long)
; stack: v35 @ [stack-0x168] (unsigned long)
; stack: v36 @ [stack-0x160] (unsigned long)
; stack: v37 @ [stack-0x158] (unsigned long)
; stack: v38 @ [stack-0x150] (char[16])
; stack: v39 @ [stack-0x140] (char[16])
; stack: v40 @ [stack-0x130] (unsigned long)
; stack: v41 @ [stack-0x128] (unsigned long)
; stack: v42 @ [stack-0x120] (unsigned long)
; stack: v43 @ [stack-0x118] (unsigned long)
; stack: v44 @ [stack-0x110] (unsigned long)
; stack: v45 @ [stack-0x108] (unsigned long)
; stack: v46 @ [stack-0xf8] (unsigned int)
; stack: v47 @ [stack-0xf4] (undefined3)
; stack: v9 @ [stack-0xf0] (char)
; stack: v48 @ [stack-0xef] (unsigned int)
; stack: v49 @ [stack-0xeb] (undefined3)
; stack: v50 @ [stack-0xe8] (unsigned long)
; stack: v51 @ [stack-0xe0] (unsigned long)
; stack: v52 @ [stack-0xd8] (unsigned long)
; stack: v53 @ [stack-0xd0] (unsigned long)
; stack: v54 @ [stack-0xc8] (unsigned long)
; stack: v55 @ [stack-0xc0] (unsigned long)
; stack: v56 @ [stack-0xb8] (unsigned long)
; stack: v57 @ [stack-0xb0] (unsigned long)
; stack: v58 @ [stack-0xa8] (unsigned long)
; stack: v59 @ [stack-0xa0] (unsigned long)
; stack: v60 @ [stack-0x98] (unsigned long)
; stack: v61 @ [stack-0x90] (char)
; stack: v62 @ [stack-0x8f] (undefined7)
; stack: v63 @ [stack-0x88] (unsigned long)
; stack: v64 @ [stack-0x80] (undefined1)
; stack: v65 @ [stack-0x7f] (unsigned int)
; stack: v66 @ [stack-0x7b] (undefined3)
; stack: v67 @ [stack-0x78] (unsigned int)
; stack: v68 @ [stack-0x74] (unsigned int)
; stack: v8 @ [stack-0x70] (unsigned char)
; stack: v69 @ [stack-0x6f] (unsigned char)
; stack: v70 @ [stack-0x6e] (char)
; stack: v3 @ [stack-0x6d] (char[16])
; stack: v71 @ [stack-0x5d] (unsigned int)
; stack: v72 @ [stack-0x59] (unsigned char)
; stack: v73 @ [stack-0x58] (char *)
; stack: local_1e8 @ [stack-0x1e8] (undefined8)
; stack: local_50 @ [stack-0x50] (undefined8)
; stack: local_48 @ [stack-0x48] (undefined8)
; stack: local_40 @ [stack-0x40] (undefined8)
; stack: local_38 @ [stack-0x38] (undefined8)
; stack: local_30 @ [stack-0x30] (undefined8)
; stack: local_28 @ [stack-0x28] (undefined8)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)

; decode_compact_link_location @ 0x1061d190c, 844 bytes
  1061d190c: fa 67 bb a9               stp        x26, x25, [sp, #-0x50]!
  1061d1910: f8 5f 01 a9               stp        x24, x23, [sp, #0x10]
  1061d1914: f6 57 02 a9               stp        x22, x21, [sp, #0x20]
  1061d1918: f4 4f 03 a9               stp        x20, x19, [sp, #0x30]
  1061d191c: fd 7b 04 a9               stp        x29, x30, [sp, #0x40]
  1061d1920: fd 03 01 91               add        x29, sp, #0x40
  1061d1924: ff 83 07 d1               sub        sp, sp, #0x1e0
  1061d1928: f3 03 08 aa               mov        x19, x8
  1061d192c: 28 4c 01 d1               sub        x8, x1, #0x53
  1061d1930: 1f 4d 01 b1               cmn        x8, #0x53
  1061d1934: 89 15 00 54               b.ls       0x1061d1be4
  1061d1938: 19 00 40 39               ldrb       w25, [x0]
  1061d193c: 3f 7f 00 71               cmp        w25, #0x1f
  1061d1940: a8 15 00 54               b.hi       0x1061d1bf4
  1061d1944: 28 07 00 12               and        w8, w25, #0x3
  1061d1948: 3f 3f 00 71               cmp        w25, #0xf
  1061d194c: 04 99 40 7a               ccmp       w8, #0x0, #0x4, ls
  1061d1950: a1 15 00 54               b.ne       0x1061d1c04
  1061d1954: f4 03 02 aa               mov        x20, x2
  1061d1958: 22 7f 03 53               lsr        w2, w25, #0x3
  1061d195c: 28 04 00 d1               sub        x8, x1, #0x1
  1061d1960: 09 04 00 91               add        x9, x0, #0x1
  1061d1964: e9 23 00 a9               stp        x9, x8, [sp]
  1061d1968: a2 73 1b 38               sturb      w2, [x29, #-0x49]
  1061d196c: 23 07 01 53               ubfx       w3, w25, #0x1, #0x1
  1061d1970: a3 03 1a 38               sturb      w3, [x29, #-0x60]
  1061d1974: 28 03 00 12               and        w8, w25, #0x1
  1061d1978: a8 13 1a 38               sturb      w8, [x29, #-0x5f]
  1061d197c: a8 83 01 d1               sub        x8, x29, #0x60
  1061d1980: 49 00 80 52               mov        w9, #0x2
  1061d1984: a9 23 1a 38               sturb      w9, [x29, #-0x5e]
  1061d1988: e9 03 00 91               mov        x9, sp
  1061d198c: a9 83 1b f8               stur       x9, [x29, #-0x48]
  1061d1990: a0 83 03 d1               sub        x0, x29, #0xe0
  1061d1994: 24 03 00 12               and        w4, w25, #0x1
  1061d1998: 05 01 7f b2               orr        x5, x8, #0x2
  1061d199c: e6 03 00 91               mov        x6, sp
  1061d19a0: e1 03 14 aa               mov        x1, x20
  1061d19a4: cb f4 ff 97               bl         0x1061cecd0
  1061d19a8: b5 03 52 38               ldurb      w21, [x29, #-0xe0]
  1061d19ac: bf fe 03 71               cmp        w21, #0xff
  1061d19b0: c1 00 00 54               b.ne       0x1061d19c8
  1061d19b4: a0 83 52 f8               ldur       x0, [x29, #-0xd8]
  1061d19b8: 60 06 00 f9               str        x0, [x19, #0x8]
  1061d19bc: e8 1f 80 52               mov        w8, #0xff
  1061d19c0: 68 02 00 39               strb       w8, [x19]
  1061d19c4: 3d 00 00 14               b          0x1061d1ab8
  1061d19c8: f8 e3 02 91               add        x24, sp, #0xb8
  1061d19cc: 08 93 48 b8               ldur       w8, [x24, #0x89]
  1061d19d0: e8 bb 00 b9               str        w8, [sp, #0xb8]
  1061d19d4: a8 43 52 b8               ldur       w8, [x29, #-0xdc]
  1061d19d8: 08 33 00 b8               stur       w8, [x24, #0x3]
  1061d19dc: b6 83 52 f8               ldur       x22, [x29, #-0xd8]
  1061d19e0: a0 87 7a ad               ldp        q0, q1, [x29, #-0xb0]
  1061d19e4: e0 07 04 ad               stp        q0, q1, [sp, #0x80]
  1061d19e8: a0 03 d7 3c               ldur       q0, [x29, #-0x90]
  1061d19ec: e0 2b 80 3d               str        q0, [sp, #0xa0]
  1061d19f0: a1 83 79 ad               ldp        q1, q0, [x29, #-0xd0]
  1061d19f4: e1 03 03 ad               stp        q1, q0, [sp, #0x60]
  1061d19f8: b7 03 58 38               ldurb      w23, [x29, #-0x80]
  1061d19fc: 00 93 ce 3c               ldur       q0, [x24, #0xe9]
  1061d1a00: 08 93 4f b8               ldur       w8, [x24, #0xf9]
  1061d1a04: e8 53 00 b9               str        w8, [sp, #0x50]
  1061d1a08: e0 13 80 3d               str        q0, [sp, #0x40]
  1061d1a0c: 08 d3 4f f8               ldur       x8, [x24, #0xfd]
  1061d1a10: e8 1b 00 f9               str        x8, [sp, #0x30]
  1061d1a14: a8 c3 59 b8               ldur       w8, [x29, #-0x64]
  1061d1a18: e8 73 03 b8               stur       w8, [sp, #0x37]
  1061d1a1c: d9 05 10 37               tbnz       w25, #0x2, 0x1061d1ad4
  1061d1a20: e8 1f 80 52               mov        w8, #0xff
  1061d1a24: ea 07 40 f9               ldr        x10, [sp, #0x8]
  1061d1a28: 6a 0d 00 b5               cbnz       x10, 0x1061d1bd4
  1061d1a2c: ea bb 40 b9               ldr        w10, [sp, #0xb8]
  1061d1a30: 6a 12 00 b8               stur       w10, [x19, #0x1]
  1061d1a34: 0a 33 40 b8               ldur       w10, [x24, #0x3]
  1061d1a38: 6a 06 00 b9               str        w10, [x19, #0x4]
  1061d1a3c: e0 07 44 ad               ldp        q0, q1, [sp, #0x80]
  1061d1a40: 60 86 01 ad               stp        q0, q1, [x19, #0x30]
  1061d1a44: e0 2b c0 3d               ldr        q0, [sp, #0xa0]
  1061d1a48: 60 16 80 3d               str        q0, [x19, #0x50]
  1061d1a4c: e1 03 43 ad               ldp        q1, q0, [sp, #0x60]
  1061d1a50: 61 82 00 ad               stp        q1, q0, [x19, #0x10]
  1061d1a54: ea 53 40 b9               ldr        w10, [sp, #0x50]
  1061d1a58: 6a 12 07 b8               stur       w10, [x19, #0x71]
  1061d1a5c: e0 13 c0 3d               ldr        q0, [sp, #0x40]
  1061d1a60: 60 12 86 3c               stur       q0, [x19, #0x61]
  1061d1a64: ea 73 43 b8               ldur       w10, [sp, #0x37]
  1061d1a68: 6a 7e 00 b9               str        w10, [x19, #0x7c]
  1061d1a6c: ea 1b 40 f9               ldr        x10, [sp, #0x30]
  1061d1a70: 6a 52 07 f8               stur       x10, [x19, #0x75]
  1061d1a74: 0a 33 48 b8               ldur       w10, [x24, #0x83]
  1061d1a78: 6a 86 00 b9               str        w10, [x19, #0x84]
  1061d1a7c: aa 83 51 b8               ldur       w10, [x29, #-0xe8]
  1061d1a80: 6a 12 08 b8               stur       w10, [x19, #0x81]
  1061d1a84: e1 03 46 ad               ldp        q1, q0, [sp, #0xc0]
  1061d1a88: 61 82 04 ad               stp        q1, q0, [x19, #0x90]
  1061d1a8c: e0 87 48 ad               ldp        q0, q1, [sp, #0x110]
  1061d1a90: 60 06 07 ad               stp        q0, q1, [x19, #0xe0]
  1061d1a94: e1 8b 47 ad               ldp        q1, q2, [sp, #0xf0]
  1061d1a98: 61 0a 06 ad               stp        q1, q2, [x19, #0xc0]
  1061d1a9c: e0 3b c0 3d               ldr        q0, [sp, #0xe0]
  1061d1aa0: 60 2e 80 3d               str        q0, [x19, #0xb0]
  1061d1aa4: 75 02 00 39               strb       w21, [x19]
  1061d1aa8: 76 06 00 f9               str        x22, [x19, #0x8]
  1061d1aac: 77 82 01 39               strb       w23, [x19, #0x60]
  1061d1ab0: 68 02 02 39               strb       w8, [x19, #0x80]
  1061d1ab4: 69 46 00 f9               str        x9, [x19, #0x88]
  1061d1ab8: ff 83 07 91               add        sp, sp, #0x1e0
  1061d1abc: fd 7b 44 a9               ldp        x29, x30, [sp, #0x40]
  1061d1ac0: f4 4f 43 a9               ldp        x20, x19, [sp, #0x30]
  1061d1ac4: f6 57 42 a9               ldp        x22, x21, [sp, #0x20]
  1061d1ac8: f8 5f 41 a9               ldp        x24, x23, [sp, #0x10]
  1061d1acc: fa 67 c5 a8               ldp        x26, x25, [sp], #0x50
  1061d1ad0: c0 03 5f d6               ret
  1061d1ad4: e8 07 40 f9               ldr        x8, [sp, #0x8]
  1061d1ad8: 68 0a 00 b4               cbz        x8, 0x1061d1c24
  1061d1adc: e9 03 40 f9               ldr        x9, [sp]
  1061d1ae0: 0a 05 00 d1               sub        x10, x8, #0x1
  1061d1ae4: 28 15 40 38               ldrb       w8, [x9], #0x1
  1061d1ae8: e9 2b 00 a9               stp        x9, x10, [sp]
  1061d1aec: 1f 7d 00 71               cmp        w8, #0x1f
  1061d1af0: 28 0a 00 54               b.hi       0x1061d1c34
  1061d1af4: 02 05 00 12               and        w2, w8, #0x3
  1061d1af8: 5f 04 00 71               cmp        w2, #0x1
  1061d1afc: 49 01 00 54               b.ls       0x1061d1b24
  1061d1b00: 68 01 10 36               tbz        w8, #0x2, 0x1061d1b2c
  1061d1b04: bf 0a 00 71               cmp        w21, #0x2
  1061d1b08: 01 0a 00 54               b.ne       0x1061d1c48
  1061d1b0c: e0 13 c0 3d               ldr        q0, [sp, #0x40]
  1061d1b10: e0 07 80 3d               str        q0, [sp, #0x10]
  1061d1b14: e9 53 40 b9               ldr        w9, [sp, #0x50]
  1061d1b18: e9 23 00 b9               str        w9, [sp, #0x20]
  1061d1b1c: e9 03 17 aa               mov        x9, x23
  1061d1b20: 04 00 00 14               b          0x1061d1b30
  1061d1b24: 1f 11 00 71               cmp        w8, #0x4
  1061d1b28: 62 07 00 54               b.cs       0x1061d1c14
  1061d1b2c: 49 00 80 52               mov        w9, #0x2
  1061d1b30: aa 83 01 d1               sub        x10, x29, #0x60
  1061d1b34: 0b 01 1d 12               and        w11, w8, #0x8
  1061d1b38: 1f 3d 00 71               cmp        w8, #0xf
  1061d1b3c: e4 97 9f 1a               cset       w4, hi
  1061d1b40: 7f 01 00 71               cmp        w11, #0x0
  1061d1b44: e3 07 9f 1a               cset       w3, ne
  1061d1b48: a2 73 1b 38               sturb      w2, [x29, #-0x49]
  1061d1b4c: 68 7d 03 53               lsr        w8, w11, #0x3
  1061d1b50: a8 03 1a 38               sturb      w8, [x29, #-0x60]
  1061d1b54: a4 13 1a 38               sturb      w4, [x29, #-0x5f]
  1061d1b58: a8 83 01 d1               sub        x8, x29, #0x60
  1061d1b5c: a9 23 1a 38               sturb      w9, [x29, #-0x5e]
  1061d1b60: e0 07 c0 3d               ldr        q0, [sp, #0x10]
  1061d1b64: 40 31 80 3c               stur       q0, [x10, #0x3]
  1061d1b68: e9 23 40 b9               ldr        w9, [sp, #0x20]
  1061d1b6c: 49 31 01 b8               stur       w9, [x10, #0x13]
  1061d1b70: e9 03 00 91               mov        x9, sp
  1061d1b74: a9 83 1b f8               stur       x9, [x29, #-0x48]
  1061d1b78: a0 83 03 d1               sub        x0, x29, #0xe0
  1061d1b7c: 05 01 7f b2               orr        x5, x8, #0x2
  1061d1b80: e6 03 00 91               mov        x6, sp
  1061d1b84: e1 03 14 aa               mov        x1, x20
  1061d1b88: 52 f4 ff 97               bl         0x1061cecd0
  1061d1b8c: a8 03 52 38               ldurb      w8, [x29, #-0xe0]
  1061d1b90: 1f fd 03 71               cmp        w8, #0xff
  1061d1b94: 00 f1 ff 54               b.eq       0x1061d19b4
  1061d1b98: 09 93 48 b8               ldur       w9, [x24, #0x89]
  1061d1b9c: a9 83 11 b8               stur       w9, [x29, #-0xe8]
  1061d1ba0: a9 43 52 b8               ldur       w9, [x29, #-0xdc]
  1061d1ba4: 09 33 08 b8               stur       w9, [x24, #0x83]
  1061d1ba8: a9 83 52 f8               ldur       x9, [x29, #-0xd8]
  1061d1bac: a0 87 7b ad               ldp        q0, q1, [x29, #-0x90]
  1061d1bb0: e0 07 08 ad               stp        q0, q1, [sp, #0x100]
  1061d1bb4: a0 03 d9 3c               ldur       q0, [x29, #-0x70]
  1061d1bb8: e0 4b 80 3d               str        q0, [sp, #0x120]
  1061d1bbc: a0 87 79 ad               ldp        q0, q1, [x29, #-0xd0]
  1061d1bc0: e0 07 06 ad               stp        q0, q1, [sp, #0xc0]
  1061d1bc4: a1 83 7a ad               ldp        q1, q0, [x29, #-0xb0]
  1061d1bc8: e1 03 07 ad               stp        q1, q0, [sp, #0xe0]
  1061d1bcc: ea 07 40 f9               ldr        x10, [sp, #0x8]
  1061d1bd0: ea f2 ff b4               cbz        x10, 0x1061d1a2c
  1061d1bd4: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1bd8: 00 e8 18 91               add        x0, x0, #0x63a
  1061d1bdc: 81 03 80 52               mov        w1, #0x1c
  1061d1be0: 18 00 00 14               b          0x1061d1c40
  1061d1be4: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1be8: 00 cc 1a 91               add        x0, x0, #0x6b3
  1061d1bec: 81 03 80 52               mov        w1, #0x1c
  1061d1bf0: 14 00 00 14               b          0x1061d1c40
  1061d1bf4: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1bf8: 00 48 1a 91               add        x0, x0, #0x692
  1061d1bfc: 21 04 80 52               mov        w1, #0x21
  1061d1c00: 10 00 00 14               b          0x1061d1c40
  1061d1c04: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1c08: 00 f0 17 91               add        x0, x0, #0x5fc
  1061d1c0c: 01 04 80 52               mov        w1, #0x20
  1061d1c10: 0c 00 00 14               b          0x1061d1c40
  1061d1c14: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1c18: 00 70 18 91               add        x0, x0, #0x61c
  1061d1c1c: c1 03 80 52               mov        w1, #0x1e
  1061d1c20: 08 00 00 14               b          0x1061d1c40
  1061d1c24: 20 82 01 b0               adrp       x0, 0x109216000
  1061d1c28: 00 38 3a 91               add        x0, x0, #0xe8e
  1061d1c2c: e1 02 80 52               mov        w1, #0x17
  1061d1c30: 04 00 00 14               b          0x1061d1c40
  1061d1c34: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1c38: 00 dc 19 91               add        x0, x0, #0x677
  1061d1c3c: 61 03 80 52               mov        w1, #0x1b
  1061d1c40: 0c f5 35 94               bl         0x106f4f070
  1061d1c44: 5d ff ff 17               b          0x1061d19b8
  1061d1c48: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1c4c: 00 58 19 91               add        x0, x0, #0x656
  1061d1c50: 21 04 80 52               mov        w1, #0x21
  1061d1c54: fb ff ff 17               b          0x1061d1c40

__RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28encode_compact_link_location:  ; 0x1061d1c58
; arg:   param_1 (long *)
; arg:   param_2 (unsigned char *)
; arg:   param_3 (unsigned char *)
; stack: v2 @ [stack-0x88] (long)
; stack: v9 @ [stack-0x80] (char *)
; stack: v10 @ [stack-0x78] (long)
; stack: v11 @ [stack-0x69] (long)
; stack: v12 @ [stack-0x61] (long)
; stack: v13 @ [stack-0x59] (int)
; stack: v14 @ [stack-0x54] (long)
; stack: v15 @ [stack-0x4c] (long)
; stack: v16 @ [stack-0x44] (int)
; stack: local_90 @ [stack-0x90] (undefined8)
; stack: local_40 @ [stack-0x40] (undefined8)
; stack: local_38 @ [stack-0x38] (undefined8)
; stack: local_30 @ [stack-0x30] (undefined8)
; stack: local_28 @ [stack-0x28] (undefined8)
; stack: local_20 @ [stack-0x20] (undefined8)
; stack: local_18 @ [stack-0x18] (undefined8)
; stack: local_10 @ [stack-0x10] (undefined8)
; stack: local_8 @ [stack-0x8] (undefined8)

; encode_compact_link_location @ 0x1061d1c58, 568 bytes
  1061d1c58: ff 43 02 d1               sub        sp, sp, #0x90
  1061d1c5c: f8 5f 05 a9               stp        x24, x23, [sp, #0x50]
  1061d1c60: f6 57 06 a9               stp        x22, x21, [sp, #0x60]
  1061d1c64: f4 4f 07 a9               stp        x20, x19, [sp, #0x70]
  1061d1c68: fd 7b 08 a9               stp        x29, x30, [sp, #0x80]
  1061d1c6c: fd 03 02 91               add        x29, sp, #0x80
  1061d1c70: f4 03 01 aa               mov        x20, x1
  1061d1c74: f5 03 00 aa               mov        x21, x0
  1061d1c78: f3 03 08 aa               mov        x19, x8
  1061d1c7c: 16 00 40 39               ldrb       w22, [x0]
  1061d1c80: a1 00 00 b4               cbz        x1, 0x1061d1c94
  1061d1c84: 80 22 00 91               add        x0, x20, #0x8
  1061d1c88: a1 22 00 91               add        x1, x21, #0x8
  1061d1c8c: bc 14 00 94               bl         0x1061d6f7c
  1061d1c90: 80 0e 00 34               cbz        w0, 0x1061d1e60
  1061d1c94: 96 00 00 34               cbz        w22, 0x1061d1ca4
  1061d1c98: df 06 00 71               cmp        w22, #0x1
  1061d1c9c: 01 0a 00 54               b.ne       0x1061d1ddc
  1061d1ca0: 16 01 80 52               mov        w22, #0x8
  1061d1ca4: 17 00 80 52               mov        w23, #0x0
  1061d1ca8: c8 02 1e 32               orr        w8, w22, #0x4
  1061d1cac: 9f 02 00 f1               cmp        x20, #0x0
  1061d1cb0: d6 02 88 1a               csel       w22, w22, w8, eq
  1061d1cb4: 58 d3 c1 96               bl         0x101246a14
  1061d1cb8: 20 00 80 52               mov        w0, #0x1
  1061d1cbc: 21 00 80 52               mov        w1, #0x1
  1061d1cc0: 51 d3 c1 96               bl         0x101246a04
  1061d1cc4: 20 0b 00 b4               cbz        x0, 0x1061d1e28
  1061d1cc8: 16 00 00 39               strb       w22, [x0]
  1061d1ccc: 28 00 80 52               mov        w8, #0x1
  1061d1cd0: e8 83 00 a9               stp        x8, x0, [sp, #0x8]
  1061d1cd4: e8 0f 00 f9               str        x8, [sp, #0x18]
  1061d1cd8: e2 23 00 91               add        x2, sp, #0x8
  1061d1cdc: e0 03 15 aa               mov        x0, x21
  1061d1ce0: 01 00 80 52               mov        w1, #0x0
  1061d1ce4: 9b fe ff 97               bl         0x1061d1750
  1061d1ce8: 74 06 00 b4               cbz        x20, 0x1061d1db4
  1061d1cec: 96 02 40 39               ldrb       w22, [x20]
  1061d1cf0: df 0a 00 71               cmp        w22, #0x2
  1061d1cf4: 41 04 00 54               b.ne       0x1061d1d7c
  1061d1cf8: 88 06 40 39               ldrb       w8, [x20, #0x1]
  1061d1cfc: 89 e2 41 39               ldrb       w9, [x20, #0x78]
  1061d1d00: 4a 00 80 52               mov        w10, #0x2
  1061d1d04: 4b 01 80 52               mov        w11, #0xa
  1061d1d08: 3f 01 00 71               cmp        w9, #0x0
  1061d1d0c: 69 11 8a 1a               csel       w9, w11, w10, ne
  1061d1d10: 28 01 08 2a               orr        w8, w9, w8
  1061d1d14: 89 82 41 39               ldrb       w9, [x20, #0x60]
  1061d1d18: 2a 01 00 72               ands       w10, w9, #0x1
  1061d1d1c: 09 01 1c 32               orr        w9, w8, #0x10
  1061d1d20: 36 01 88 1a               csel       w22, w9, w8, eq
  1061d1d24: d7 02 00 36               tbz        w23, #0x0, 0x1061d1d7c
  1061d1d28: 88 92 46 f8               ldur       x8, [x20, #0x69]
  1061d1d2c: 89 12 46 f8               ldur       x9, [x20, #0x61]
  1061d1d30: 8e 12 47 b8               ldur       w14, [x20, #0x71]
  1061d1d34: ad 82 41 39               ldrb       w13, [x21, #0x60]
  1061d1d38: ab 12 46 f8               ldur       x11, [x21, #0x61]
  1061d1d3c: ac 92 46 f8               ldur       x12, [x21, #0x69]
  1061d1d40: af 12 47 b8               ldur       w15, [x21, #0x71]
  1061d1d44: ec f3 02 f8               stur       x12, [sp, #0x2f]
  1061d1d48: eb 73 02 f8               stur       x11, [sp, #0x27]
  1061d1d4c: ef 73 03 b8               stur       w15, [sp, #0x37]
  1061d1d50: e8 43 04 f8               stur       x8, [sp, #0x44]
  1061d1d54: e9 c3 03 f8               stur       x9, [sp, #0x3c]
  1061d1d58: af 01 00 12               and        w15, w13, #0x1
  1061d1d5c: ff 01 2a 6b               cmp        w15, w10, UXTB
  1061d1d60: ee c3 04 b8               stur       w14, [sp, #0x4c]
  1061d1d64: c1 00 00 54               b.ne       0x1061d1d7c
  1061d1d68: 6d 06 00 36               tbz        w13, #0x0, 0x1061d1e34
  1061d1d6c: 9f 01 08 eb               cmp        x12, x8
  1061d1d70: 60 01 49 fa               ccmp       x11, x9, #0x0, eq
  1061d1d74: 41 00 00 54               b.ne       0x1061d1d7c
  1061d1d78: d6 02 1e 32               orr        w22, w22, #0x4
  1061d1d7c: f5 0f 40 f9               ldr        x21, [sp, #0x18]
  1061d1d80: e8 07 40 f9               ldr        x8, [sp, #0x8]
  1061d1d84: bf 02 08 eb               cmp        x21, x8
  1061d1d88: 61 00 00 54               b.ne       0x1061d1d94
  1061d1d8c: e0 23 00 91               add        x0, sp, #0x8
  1061d1d90: 06 46 38 94               bl         0x106fe35a8
  1061d1d94: e8 0b 40 f9               ldr        x8, [sp, #0x10]
  1061d1d98: 16 69 35 38               strb       w22, [x8, x21, LSL ]
  1061d1d9c: a8 06 00 91               add        x8, x21, #0x1
  1061d1da0: e8 0f 00 f9               str        x8, [sp, #0x18]
  1061d1da4: c1 0a 02 53               ubfx       w1, w22, #0x2, #0x1
  1061d1da8: e2 23 00 91               add        x2, sp, #0x8
  1061d1dac: e0 03 14 aa               mov        x0, x20
  1061d1db0: 68 fe ff 97               bl         0x1061d1750
  1061d1db4: e0 83 c0 3c               ldur       q0, [sp, #0x8]
  1061d1db8: 60 02 80 3d               str        q0, [x19]
  1061d1dbc: e8 0f 40 f9               ldr        x8, [sp, #0x18]
  1061d1dc0: 68 0a 00 f9               str        x8, [x19, #0x10]
  1061d1dc4: fd 7b 48 a9               ldp        x29, x30, [sp, #0x80]
  1061d1dc8: f4 4f 47 a9               ldp        x20, x19, [sp, #0x70]
  1061d1dcc: f6 57 46 a9               ldp        x22, x21, [sp, #0x60]
  1061d1dd0: f8 5f 45 a9               ldp        x24, x23, [sp, #0x50]
  1061d1dd4: ff 43 02 91               add        sp, sp, #0x90
  1061d1dd8: c0 03 5f d6               ret
  1061d1ddc: a8 06 40 39               ldrb       w8, [x21, #0x1]
  1061d1de0: 09 02 80 52               mov        w9, #0x10
  1061d1de4: 0a 03 80 52               mov        w10, #0x18
  1061d1de8: 1f 01 00 71               cmp        w8, #0x0
  1061d1dec: 48 11 89 1a               csel       w8, w10, w9, ne
  1061d1df0: 09 01 1e 32               orr        w9, w8, #0x4
  1061d1df4: 9f 02 00 f1               cmp        x20, #0x0
  1061d1df8: 08 01 89 1a               csel       w8, w8, w9, eq
  1061d1dfc: a9 e2 41 39               ldrb       w9, [x21, #0x78]
  1061d1e00: 08 05 09 2a               orr        w8, w8, w9, LSL #0x1
  1061d1e04: a9 82 41 39               ldrb       w9, [x21, #0x60]
  1061d1e08: 28 01 00 33               bfxil      w8, w9, #0x0, #0x1
  1061d1e0c: 16 01 00 52               eor        w22, w8, #0x1
  1061d1e10: 37 00 80 52               mov        w23, #0x1
  1061d1e14: 00 d3 c1 96               bl         0x101246a14
  1061d1e18: 20 00 80 52               mov        w0, #0x1
  1061d1e1c: 21 00 80 52               mov        w1, #0x1
  1061d1e20: f9 d2 c1 96               bl         0x101246a04
  1061d1e24: 20 f5 ff b5               cbnz       x0, 0x1061d1cc8
  1061d1e28: 20 00 80 52               mov        w0, #0x1
  1061d1e2c: 21 00 80 52               mov        w1, #0x1
  1061d1e30: 19 46 38 94               bl         0x106fe3694
  1061d1e34: e8 73 42 f8               ldur       x8, [sp, #0x27]
  1061d1e38: e9 c3 43 f8               ldur       x9, [sp, #0x3c]
  1061d1e3c: ea f3 42 f8               ldur       x10, [sp, #0x2f]
  1061d1e40: eb 43 44 f8               ldur       x11, [sp, #0x44]
  1061d1e44: ec 73 43 b8               ldur       w12, [sp, #0x37]
  1061d1e48: ed c3 44 b8               ldur       w13, [sp, #0x4c]
  1061d1e4c: 1f 01 09 eb               cmp        x8, x9
  1061d1e50: 40 01 4b fa               ccmp       x10, x11, #0x0, eq
  1061d1e54: 80 01 4d fa               ccmp       x12, x13, #0x0, eq
  1061d1e58: 21 f9 ff 54               b.ne       0x1061d1d7c
  1061d1e5c: c7 ff ff 17               b          0x1061d1d78
  1061d1e60: 20 82 01 d0               adrp       x0, 0x109217000
  1061d1e64: 00 3c 1b 91               add        x0, x0, #0x6cf
  1061d1e68: 41 05 80 52               mov        w1, #0x2a
  1061d1e6c: 81 f4 35 94               bl         0x106f4f070
  1061d1e70: 08 00 80 92               mov        x8, #-0x1
  1061d1e74: 68 02 00 a9               stp        x8, x0, [x19]
  1061d1e78: fd 7b 48 a9               ldp        x29, x30, [sp, #0x80]
  1061d1e7c: f4 4f 47 a9               ldp        x20, x19, [sp, #0x70]
  1061d1e80: f6 57 46 a9               ldp        x22, x21, [sp, #0x60]
  1061d1e84: f8 5f 45 a9               ldp        x24, x23, [sp, #0x50]
  1061d1e88: ff 43 02 91               add        sp, sp, #0x90
  1061d1e8c: c0 03 5f d6               ret

