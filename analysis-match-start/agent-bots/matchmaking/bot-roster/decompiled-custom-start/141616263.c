// Requested: 141616263
// Entry: 141616263
// End: 1416162de
// Status: ok

void FUN_141616263(void)

{
  longlong lVar1;
  longlong lVar2;
  longlong lVar3;
  longlong *unaff_RBP;
  longlong *unaff_RDI;
  
  do {
    lVar1 = *unaff_RDI;
    if (lVar1 != 0) {
      lVar2 = FUN_141baed60();
      if (((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
          (*(longlong *)
            (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) +
            (longlong)*(int *)(lVar2 + 0x38) * 8) == lVar2 + 0x30)) &&
         (lVar2 = *(longlong *)(lVar1 + 0x228), lVar2 != 0)) {
        lVar3 = FUN_141aef960();
        lVar2 = *(longlong *)(lVar2 + 0x10);
        if ((*(int *)(lVar3 + 0x38) <= *(int *)(lVar2 + 0x38)) &&
           (*(longlong *)(*(longlong *)(lVar2 + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8) ==
            lVar3 + 0x30)) {
          FUN_141616d40(lVar1,*(undefined1 *)(lVar1 + 0x3e4));
        }
      }
    }
    unaff_RDI = unaff_RDI + 1;
  } while (unaff_RDI != unaff_RBP);
  return;
}

