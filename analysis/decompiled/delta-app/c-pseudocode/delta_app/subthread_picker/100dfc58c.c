// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::subthread_picker::entries_for_parent
// Address: 0x100dfc58c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app16subthread_picker18entries_for_parent(char (*a0)[16],unsigned long a1,unsigned long *a2)
{
  char v1 [16]; // q0 | stack - 0xb0 | stack - 0xb8
  long v2; // stack - 0xa0 | x26
  long v3; // stack - 0x98 | x25
  long v4; // stack - 0xd8 | x9
  unsigned long *v5; // d0 | stack - 0x80 | x9
  long v6; // stack - 0x98 | stack - 0xa0 | x25 | x26
  unsigned long v7; // stack - 0xa8 | x8
  long v8; // x1 | x22
  unsigned long v9; // x23
  long v10; // stack - 0xd0 | x9
  unsigned long v11; // stack - 0x90 | stack - 0xb8 | x24 | x8
  long v12; // stack - 0x70 | stack - 0xb0 | x0
  long v13; // stack - 0x98 | x25
  unsigned long v14; // stack - 0x90 | stack - 0xa0 | x24 | x26 | x8
  long v15; // stack - 0x88 | x8
  unsigned long v16; // q0 | stack - 0x78
  char v17 [16]; // q1 | stack - 0x68 | stack - 0x70 | stack - 0xb0 | x0 | x20
  char v18 [16]; // q0 | stack - 0x60
  
  v5 = (unsigned long *)*a2;
  v16 = a2[1];
  *(unsigned __int128 *)v17 = *(char (*)[16])&a2[2];
  *(unsigned __int128 *)v18 = *(char (*)[16])&a2[4];
  __RNvNtCs8hsSsqM5tuH_9delta_app11thread_list26attached_subagent_statuses(&v4,a1,&v5);
  v5 = (unsigned long *)*a2;
  v16 = a2[1];
  *(unsigned __int128 *)v17 = *(char (*)[16])&a2[2];
  *(unsigned __int128 *)v18 = *(char (*)[16])&a2[4];
  __RNvMsa_NtCsf6Ugp14WWaS_9delta_app9workspaceNtB5_9Workspace26child_threads_newest_first(&v6,a1,&v5);
  v8 = v14 * 0x90;
  if (v14 <= 0xe38e38e38e38e3) goto label_100dfc624;
  v9 = 0;
  while( true ) {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v9,v8);
label_100dfc624:
    v3 = v13;
    v2 = v6;
    if (!v8) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v9 = 8;
    v12 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v8,8);
    if (v12) {
      v11 = v14;
label_100dfc654:
      v15 = v3 + v14 * 0x10;
      v5 = &v7;
      v7 = 0;
      v6 = v3;
      v14 = v2;
      *(unsigned long *)&v18[8] = (unsigned long)&v4;
      *(unsigned long *)v18 = (unsigned long)a2;
      v16 = 0;
      *(unsigned long *)&v17[8] = a1;
      *(unsigned long *)v17 = v12;
      __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCsf6Ugp14WWaS_9delta_app9workspace17StoredChildThreadENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB1Z_8adapters3map8map_foldBX_NtNtCs8IpwkmZUuEM_11thread_view16subthread_picker20SubthreadPickerEntryuNCNvNtCs8hsSsqM5tuH_9delta_app16subthread_picker18entries_for_parent0NCINvNvB1T_8for_each4callB3w_NCINvMsj_B8_INtB8_3VecB3w_E14extend_trustedINtB2Z_3MapBI_B4G_EE0E0E0EB4M_(&v6,&v5);
      *(unsigned long *)&v1[8] = v12;
      *(unsigned long *)v1 = v11;
      *a0 = *(unsigned __int128 *)v1;
      *(unsigned long *)a0[1] = v7;
      if ((v10) && (v8 = v10 * 0x11 + 0x19, v8))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4 + v10 * -0x10 + -0x10,v8,8);
      return;
    }
  }
  v11 = 0;
  v12 = 8;
  goto label_100dfc654;
}
