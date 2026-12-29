// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <worktree_mount::jujutsu_mount::JujutsuMount>::new
// Address: 0x102fcb3a8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtCs22YO9kUvf1T_14worktree_mount13jujutsu_mountNtB4_12JujutsuMount3new(void *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long *a5)
{
  char (*v1)[16]; // x0 | x25
  char v2 [16]; // d0 | q0
  unsigned long v3; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8);
  if (v1) {
    *(unsigned long *)&v2[8] = 1;
    *(unsigned long *)v2 = 1;
    *v1 = *(unsigned __int128 *)v2;
    __RNvMNtCsbDOmPPY3Dh7_4path8abs_pathNtB2_7AbsPath15to_abs_path_buf(a0,a3,a4);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join((long)a0 + 0x18,a3,a4,".jjEventListener was not inserted into the linked list, make sure you\'re not polling EventListener/listener! after it has finisheduser.nameuser.emailsigning.backendsigning.keyrevset-aliases.\"trunk()\"--remote=exact:local--colocatestruct MirroredRepositoryConfigstruct SigningConfigstruct RevsetAliasesstruct UserConfiga Display implementation returned an error unexpectedlyErrorPoisonErrorat least self has to be reallocatedinternal error: entered unreachable codea B-tree cannot use both parent tracker kindsinternal error: entered unreachable code: ascend_to only finds internal nodesinode is not a filestored worktree text snapshot is validfile is binarycalled `Result::unwrap()` on an `Err` valueordered parent tracking is not enabled for this treeinternal error: entered unreachable code: stack frames must be internal nodesBTreeCursor::start called before initializationparent tracking is not enabled for this treeinternal error: entered unreachable code: prev() ascent should land on internal nodesinternal error: entered unreachable code: depth alignment should have synced internal/leaf stateinternal error: entered unreachable code: loop above ensures top is a leaf with itemsRightBTreeNodeIdinternal error: entered unreachable code: nested siblings descend from internal nodesOverlappingIndices",3);
    ((unsigned long *)a0)[10] = a2;
    ((char (**)[16])a0)[0xb] = v1;
    ((unsigned long *)a0)[0xc] = 0x109685658;
    v3 = a5[1];
    ((unsigned long *)a0)[6] = *a5;
    ((unsigned long *)a0)[7] = v3;
    ((unsigned long *)a0)[8] = a5[2];
    ((unsigned long *)a0)[9] = a1;
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
