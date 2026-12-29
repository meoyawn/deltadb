// Generated c pseudocode; not original source.
// Address: 0x1062528ac; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB7_6Client37sync_history_with_remote_for_versions0B9_(long *a0,long *a1,unsigned long a2)
{
  char v1; // tmp_ldwn | w8
  char v2 [16]; // q0 | stack - 0x98 | stack - 0xa0
  char v3 [16]; // q0 | stack - 0x80 | stack - 0xb8 | x23 | x25
  char v4 [16]; // q2 | stack - 0xb0
  char (*v5)[16]; // x0
  char v6; // w8
  long v7; // stack - 0x78 | stack - 0xb8 | x0 | x21 | x25 | x8
  long *v8; // x21 | x22 | x8
  long v9; // x21
  unsigned long *v10; // x21 | x24
  long v11; // tmp_ldxn | x21 | x22 | x8
  long v12; // stack - 0x80 | x23
  long v13; // x24 | x25 | x8
  long v14; // stack - 0x70 | stack - 0xc0 | x26
  long v15; // x26
  long v16; // x28
  char v17; // wzr
  long v18; // d0 | stack - 0xa0
  long v19; // q0 | stack - 0x98
  char v20 [16]; // q1 | stack - 0x90
  long v21; // stack - 0x70
  
  if (*(char *)&a1[0x13]) { // branch-flip
    if (*(char *)&a1[0x13] != '\x03')
      __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994ad58); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    __RNCNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB8_19HistorySyncChannels17await_remote_sync0Ba_(v3,&a1[0xb]);
    v12 = *(unsigned long *)v3;
    v14 = v21;
label_1062529ac:
    if (v12 == -2) {
      *a0 = -2;
      v6 = 3;
      goto label_106252b48;
    }
    v7 = *(unsigned long *)&v3[8];
    if (((char *)a1)[0x91] != '\x03') { // branch-flip
      if (!((char *)a1)[0x91]) {
        v11 = a1[0xd];
        if (v11) {
          v13 = 0;
          v15 = a1[0xc];
          do {
            v16 = v15 + v13 * 0x38;
            v9 = *(long *)(v16 + 0x30);
            if (v9) {
              v10 = (unsigned long *)(*(long *)(v16 + 0x28) + 0x20);
              do {
                if (2 <= *v10)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10[-4],*v10 << 5,8);
                v10 = &v10[5];
                v9 -= 1;
              } while (v9);
            }
            if (*(long *)(v16 + 0x20))
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)(v16 + 0x28),*(long *)(v16 + 0x20) * 0x28,8);
            v13 += 1;
          } while (v13 != v11);
        }
        if (a1[0xb])
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1[0xc],a1[0xb] * 0x38,8);
      }
    }
    else {
      if (*(char *)&a1[0x11]) { // branch-flip
        if (*(char *)&a1[0x11] != '\x03') goto label_106252b1c;
        v8 = &a1[0x10];
        v11 = *v8;
        *(char *)(v11 + 0x60) = 1;
        LOAcquire();
        v1 = *(char *)(v11 + 0x40);
        *(char *)(v11 + 0x40) = '\x01';
        LORelease();
      }
      else {
        v8 = &a1[0xf];
        v11 = *v8;
        *(char *)(v11 + 0x60) = 1;
        LOAcquire();
        v1 = *(char *)(v11 + 0x40);
        *(char *)(v11 + 0x40) = '\x01';
        LORelease();
      }
      if (!v1) {
        v13 = *(long *)(v11 + 0x30);
        *(unsigned long *)(v11 + 0x30) = 0;
        *(char *)(v11 + 0x40) = v17;
        if (v13)
          (**(void **)(v13 + 0x18))(*(unsigned long *)(v11 + 0x38));
      }
      LOAcquire();
      v1 = *(char *)(v11 + 0x58);
      *(char *)(v11 + 0x58) = '\x01';
      LORelease();
      if (!v1) {
        v13 = *(long *)(v11 + 0x48);
        *(unsigned long *)(v11 + 0x48) = 0;
        *(char *)(v11 + 0x58) = v17;
        if (v13)
          (**(void **)(v13 + 8))(*(unsigned long *)(v11 + 0x50));
      }
      v11 = *(long *)*v8;
      *(long *)*v8 = v11 + -1;
      LORelease();
      if (v11 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5IxHEF41lnq_15futures_channel7oneshot5InnerINtNtCs8Mbv00yxnRz_4core6result6ResultINtNtB7_3vec3VecNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdEIBx_NtCs6SvTSpOxgPN_6anyhow5ErrorEEEE9drop_slowB2q_(v8);
      }
    }
label_106252b1c:
    v8 = (long *)a1[10];
    v11 = *v8;
    *v8 = v11 + -1;
    LORelease();
    if (v11 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client19HistorySyncChannelsE9drop_slowBK_(&a1[10]);
    }
  }
  else {
    v8 = (long *)a1[7];
    *(unsigned __int128 *)v4 = *(char (*)[16])&a1[8];
    v18 = a1[3];
    v19 = a1[4];
    *(unsigned __int128 *)v20 = *(char (*)[16])&a1[5];
    v12 = *a1;
    v11 = a1[1];
    v13 = a1[2];
    v7 = *v8;
    *(unsigned __int128 *)v3 = *(char (*)[16])&a1[8];
    if (__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client23is_history_sync_enabled(v7 + 0x10,v3) & 1) {
      v7 = __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client12history_sync(v8,v4);
      a1[10] = v7;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v5 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x38,8);
      if (!v5) {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x38);
        __RNvNtNtCs8Mbv00yxnRz_4core9panicking11panic_const28panic_const_async_fn_resumed(0x10994ad58);
      }
      *(unsigned long *)&v2[8] = v19;
      *(unsigned long *)v2 = v18;
      *v5 = *(unsigned __int128 *)v2;
      v5[1] = *(unsigned __int128 *)v20;
      *(long *)v5[2] = v12;
      *(long *)&v5[2][8] = v11;
      *(long *)v5[3] = v13;
      a1[0xb] = 1;
      a1[0xc] = (long)v5;
      a1[0xd] = 1;
      a1[0xe] = v7 + 0x10;
      *(unsigned short *)&a1[0x12] = 0;
      __RNCNvMs1d_NtCs3D23YHuNlAj_7deltadb6clientNtB8_19HistorySyncChannels17await_remote_sync0Ba_(v3,&a1[0xb],a2);
      v12 = *(unsigned long *)v3;
      v14 = v21;
      goto label_1062529ac;
    }
    v7 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb6client24HistorySyncDisabledErrorE4fromB1n_();
    if (v13) {
      v10 = (unsigned long *)(v11 + 0x20);
      do {
        if (2 <= *v10)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10[-4],*v10 << 5,8);
        v10 = &v10[5];
        v13 -= 1;
      } while (v13);
    }
    if (v12)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v12 * 0x28,8);
    v12 = -1;
  }
  *a0 = v12;
  a0[1] = v7;
  v6 = 1;
  a0[2] = v14;
label_106252b48:
  *(char *)&a1[0x13] = v6;
  return;
}
