// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_runner::system_prompt::thread_request_context
// Address: 0x10228c994; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs9gzNNEMJy83_12delta_runner13system_prompt22thread_request_context(void *a0,long a1,unsigned long a2,char *a3)
{
  char v1; // w8
  long v2; // stack - 0x68 | x0
  long v3; // stack - 0x58 | x1 | x22
  long *v4; // stack - 0x40 | x8
  unsigned long *v5; // stack - 0x50 | x0
  char v6; // w20
  long v7; // stack - 0x48 | x20
  long v8; // stack - 0x58 | x22
  unsigned long v9; // stack - 0x60 | x1
  char v10 [16]; // q0 | stack - 0x48 | stack - 0x50 | stack - 0x80 | x20 | x8
  void *v11; // stack - 0x38
  
  if (((a3) && (v1 = *a3, v1)) && (a1)) {
    v3 = 0;
    *(unsigned __int128 *)v10 = ZEXT816(1);
    v4 = &v2;
    v11 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs9gzNNEMJy83_12delta_runner;
    v2 = a1;
    v9 = a2;
    __RNvNtCs8Mbv00yxnRz_4core3fmt5write(&v3,0x109616660,0x107e081b2,&v4);
    v8 = v3;
    if (v1 == '\x01') {
      v7 = *(unsigned long *)&v10[8];
      if ((unsigned long)(v3 - *(unsigned long *)&v10[8]) < 0x132) {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs9gzNNEMJy83_12delta_runner(&v3,*(unsigned long *)&v10[8],0x132,1,1);
        v7 = *(unsigned long *)&v10[8];
      }
      v8 = v3;
      memcpy((void *)(*(unsigned long *)v10 + v7),"- Only include the link when the pull request\'s *base* repository is private. Verify with `gh repo view <owner>/<repo> --json visibility` immediately before creating the PR. The base repository may be a public upstream even when `origin` is a private fork, so check the repository the PR actually targets.\n\n## Agent Skills\n\nYou have access to the following Skills - modular capabilities that provide specialized instructions for specific tasks. When a user\'s request matches a Skill\'s description, use the `skill` tool to retrieve the full instructions. Only invoke skills listed here; prior skill invocations or references in other instructions do not establish availability.\n\n<available_skills>\n  <skill>\nbuiltinglobalproject  </skill>\n</available_skills>\n\nTo use a Skill:\n1. Identify when a user\'s request matches a Skill\'s description\n2. Use the `skill` tool with the Skill\'s `<name>` to get detailed instructions. Always include `<worktree>` when the catalog entry has a `<worktree>` field.\n        3. Follow the instructions in the Skill\n        4. If the Skill references additional files/scripts, paths resolve relative to the Skill\'s directory (the parent of `<source_path>`). For skills with source=project, use `read_file` for reading files and use `terminal` for running scripts. For skills with source=global, always use the terminal to interact with additional files.\nWebSearchSchemaThreadSchema",0x132);
      *(unsigned long *)&v10[8] = v7 + 0x132;
    }
    if (v8 != -1) {
      v6 = 0;
      v3 = v8;
      goto label_10228cab8;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v5 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x83,1);
  if (!v5)
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x83); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  *(unsigned int *)((long)v5 + 0x7f) = 0xa2e6b6e;
  v5[8] = dat_107e02de5;
  v5[9] = dat_107e02ded;
  v5[10] = dat_107e02df5;
  v5[0xb] = dat_107e02dfd;
  v5[0xc] = dat_107e02e05;
  v5[0xd] = dat_107e02e0d;
  v5[0xe] = dat_107e02e15;
  v5[0xf] = dat_107e02e1d;
  *v5 = dat_107e02da5;
  v5[1] = dat_107e02dad;
  v5[2] = dat_107e02db5;
  v5[3] = dat_107e02dbd;
  *(char (*)[16])&v5[4] = dat_107e02dc5;
  v5[6] = dat_107e02dd5;
  v5[7] = dat_107e02ddd;
  v3 = 0x83;
  v6 = 1;
  *(unsigned long *)&v10[8] = 0x83;
  *(unsigned long *)v10 = (unsigned long)v5;
label_10228cab8:
  v4 = &v3;
  v11 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(a0,0x107e080b8,&v4);
  if (v3)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v10,v3,1);
  ((char *)a0)[0x18] = v6;
  return;
}
