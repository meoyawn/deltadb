// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::BuiltInProfile>::profile
// Address: 0x104afbbd8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7profile(struct_148 *a0,unsigned char a1)
{
  void *v1; // x0 | x23
  void *v2; // x0 | x25
  unsigned long *v3; // x0 | x21 | x23
  unsigned long v4; // x1 | x22
  unsigned long *v5; // x0 | x23
  char *v6; // x24
  void *v7; // x26
  unsigned __int128 v8; // x1:x0
  
  if (a1 != 2) { // branch-flip
    if (a1 != 1) {
      v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,6);
      v4 = SUB168(v8,8);
      v5 = SUB168(v8,0);
      v3 = v5;
      if (v4) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5);
      }
      if (v3) {
        *v3 = 1;
        v3[1] = 1;
        *(unsigned int *)&v3[2] = 0x6b726f77;
        ((unsigned short *)v3)[10] = 0x7265;
        v6 = "WorkerScoutReviewerImplements the changes the parent specifies, with full tool access.Finds information in the worktrees or on the web and reports back; has terminal and web access but no file-editing tools.Verifies work already present in the worktrees, regardless of who did it, and reports problems; has terminal and web access but no file-editing tools.";
        v4 = 6;
        goto label_104afbd44;
      }
      goto label_104afbe10;
    }
    v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,5);
    v4 = SUB168(v8,8);
    v5 = SUB168(v8,0);
    v3 = v5;
    if (v4) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5);
    }
    if (!v3) goto label_104afbe10;
    *v3 = 1;
    v3[1] = 1;
    *(unsigned int *)&v3[2] = 0x756f6373;
    ((char *)v3)[0x14] = 0x74;
    v6 = "ScoutReviewerImplements the changes the parent specifies, with full tool access.Finds information in the worktrees or on the web and reports back; has terminal and web access but no file-editing tools.Verifies work already present in the worktrees, regardless of who did it, and reports problems; has terminal and web access but no file-editing tools.";
    v4 = 5;
label_104afbd44:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v1 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,1);
    if (v1) {
      memcpy(v1,v6,v4);
      v6 = *(char **)(a1 * 8UL + 0x1086b9378);
      v7 = *(void **)(a1 * 8UL + 0x10987adc0);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v2 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1);
      if (v2) {
        memcpy(v2,v7,(unsigned long)v6);
        a0->field_0xc8 = v4;
        a0->field_0x0 = v4;
        a0->field_0x8 = v1;
        a0->field_0x10 = v4;
        a0->field_0x18 = v6;
        a0->field_0x20 = v2;
        a0->field_0x28 = v6;
        a0->field_0x30 = 0xffffffffffffffff;
        a0->field_0x48 = 0xffffffffffffffff;
        a0->field_0xd4 = a1 != 1;
        a0->field_0xd0 = a1 == 0;
        *(unsigned short *)a0->field_0xd1 = 0x101;
        a0->field_0xd3 = a1 == 0;
        a0->field_0xd5 = a1;
        a0->field_0x60 = 0xffffffffffffffff;
        a0->field_0xa8 = 0;
        a0->field_0xb8 = 0;
        a0->field_0xc0 = v3;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v6); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    v8 = __RNvNtCshxvaOLs88l5_5alloc4sync32arcinner_layout_for_value_layout(1,8);
    v4 = SUB168(v8,8);
    v5 = SUB168(v8,0);
    v3 = v5;
    if (v4) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v4,v5);
    }
    if (v3) {
      *v3 = 1;
      v3[1] = 1;
      v3[2] = 0x7265776569766572;
      v6 = "ReviewerImplements the changes the parent specifies, with full tool access.Finds information in the worktrees or on the web and reports back; has terminal and web access but no file-editing tools.Verifies work already present in the worktrees, regardless of who did it, and reports problems; has terminal and web access but no file-editing tools.";
      v4 = 8;
      goto label_104afbd44;
    }
label_104afbe10:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(v5,v4);
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v4);
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v6);
}
