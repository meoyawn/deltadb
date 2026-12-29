// Generated c pseudocode; not original source.
// Address: 0x105ddacf4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvNtCs3D23YHuNlAj_7deltadb13worktree_text23coalesce_insertion_runs(long *a0,long *a1) // return-dupe x2
{
  unsigned long v1; // x10
  unsigned long v2; // x26
  unsigned long v3; // x27
  long v4; // stack - 0x98 | x28 | x8
  long v5; // d0 | stack - 0xa8 | x20 | x8
  char v6 [48]; // stack - 0x90
  char *v7; // x0
  unsigned long *v8; // x8
  long v9; // x8
  unsigned long v10; // x9
  long v11; // stack - 0xa8 | x0 | x20
  unsigned long *v12; // x20 | x24
  long v13; // x21
  unsigned long *v14; // x20 | x24
  unsigned long v15; // x25
  long v16; // q0 | stack - 0xa0 | x0 | x8
  long v17; // stack - 0x98 | x28 | x8
  
  v11 = a1[2];
  if (v11) { // branch-flip
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v16 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11 * 0x18,8);
    if (!v16)
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v11 * 0x18); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    v17 = 0;
    v13 = *a1;
    v12 = (unsigned long *)a1[1];
    v14 = v12;
    v5 = v11;
    do {
      while( true ) {
        v4 = v17;
        v2 = *v14;
        v3 = v14[1];
        v15 = v14[2];
        if (v17) break;
label_105ddadc8:
        if (v17 == v5)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtCs9suXX00Up0M_4slab5EntryNtNtNtCsbUEgOCc5a7I_12futures_util4lock5mutex6WaiterEE8grow_oneCs3D23YHuNlAj_7deltadb(&v5);
        v8 = (unsigned long *)(v16 + v4 * 0x18);
        *v8 = v2;
        v8[1] = v3;
        v8[2] = v15;
        v17 = v4 + 1;
        v14 = &v14[3];
        if (v14 == &v12[v11 * 3]) goto label_105ddae0c;
      }
      v9 = v16 + v17 * 0x18;
      v10 = *(unsigned long *)(v9 + -8);
      v1 = v10 + *(unsigned long *)(v9 + -0x18);
      if (CARRY8(v10,*(unsigned long *)(v9 + -0x18))) {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v6);
        v7 = "retained insertion source range overflowedretained insertion stored range overflowedretained insertion stored range splits a UTF-8 characterretained insertion stored range exceeds its byte storageretained insertion source range exceeds its logical extentretained insertion runs must be ordered and disjointretained insertion run must not be emptyselected insertion backing is unboundedinsertion extent overflowedinsertion extent splits a UTF-8 characterinsertion extent exceeds its byte storagea complete insertion payload must be retainablesparse overlay patch addresses past its base overlay\'s visible extentunbounded sparse overlay base run is not the final runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position";
label_105ddae98:
        v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(v7,0x2a,v6);
        *a0 = -1;
        a0[1] = v11;
label_105ddaeac:
        if (v13)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13 * 0x18,8);
        if (v5) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16,v5 * 0x18,8);
          return;
        }
        return;
      }
      if (v2 < v1) {
        v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(0x1091ddb06,0x28);
        *a0 = -1;
        a0[1] = v11;
        goto label_105ddaeac;
      }
      if (CARRY8(v10,*(unsigned long *)(v9 + -0x10))) {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v6);
        v7 = "retained insertion stored range overflowedretained insertion stored range splits a UTF-8 characterretained insertion stored range exceeds its byte storageretained insertion source range exceeds its logical extentretained insertion runs must be ordered and disjointretained insertion run must not be emptyselected insertion backing is unboundedinsertion extent overflowedinsertion extent splits a UTF-8 characterinsertion extent exceeds its byte storagea complete insertion payload must be retainablesparse overlay patch addresses past its base overlay\'s visible extentunbounded sparse overlay base run is not the final runedit_range_outside_parentedit_range_outside_receivermissing_anchormissing_deleted_textinvalid_content_projectionambiguous_alias_mappinginvalid_alias_mappinginvalid_edit_mappingedit_countedit_indexedit_rangeparent_positionreceiver_position";
        goto label_105ddae98;
      }
      if (v2 != v1 || v3 != v10 + *(unsigned long *)(v9 + -0x10)) goto label_105ddadc8;
      if (CARRY8(v10,v15)) {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v6);
        v11 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECs3D23YHuNlAj_7deltadb(0x1091ddade,0x28,v6);
        *a0 = -1;
        a0[1] = v11;
        goto label_105ddaeac;
      }
      *(unsigned long *)(v9 + -8) = v10 + v15;
      v14 = &v14[3];
    } while (v14 != &v12[v11 * 3]);
  }
  else {
    v5 = 0;
    v16 = 8;
    v17 = 0;
    v13 = *a1;
    v12 = (unsigned long *)a1[1];
  }
label_105ddae0c:
  if (v13)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v13 * 0x18,8);
  *a0 = v5;
  a0[1] = v16;
  a0[2] = v17;
  return;
}
