// Entry: 1416161b0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1416161b0(longlong *param_1)

{
  longlong *plVar1;
  int iVar2;
  uint uVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  uint uVar8;
  longlong *plVar9;
  
  uVar4 = (**(code **)(*param_1 + 0x160))();
  lVar5 = func_0x000143a637b0(uVar4,0);
  if (lVar5 != 0) {
    lVar6 = FUN_141b6f910();
    if ((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8)
        == lVar6 + 0x30)) {
      iVar2 = *(int *)(lVar5 + 0xc);
      if (iVar2 < _DAT_1461958d4) {
        uVar8 = iVar2 >> 0x1f & 0xffff;
        uVar3 = iVar2 + uVar8;
        lVar6 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                (longlong)(int)((uVar3 & 0xffff) - uVar8) * 0x18;
      }
      else {
        lVar6 = 0;
      }
      if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) {
        plVar9 = *(longlong **)(lVar5 + 0x5c8);
        plVar1 = plVar9 + *(int *)(lVar5 + 0x5d0);
        for (; plVar9 != plVar1; plVar9 = plVar9 + 1) {
          lVar5 = *plVar9;
          if (lVar5 != 0) {
            lVar6 = FUN_141baed60();
            if (((*(int *)(lVar6 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
                (*(longlong *)
                  (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
                  (longlong)*(int *)(lVar6 + 0x38) * 8) == lVar6 + 0x30)) &&
               (lVar6 = *(longlong *)(lVar5 + 0x228), lVar6 != 0)) {
              lVar7 = FUN_141aef960();
              lVar6 = *(longlong *)(lVar6 + 0x10);
              if ((*(int *)(lVar7 + 0x38) <= *(int *)(lVar6 + 0x38)) &&
                 (*(longlong *)(*(longlong *)(lVar6 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
                  == lVar7 + 0x30)) {
                FUN_141616d40(lVar5,*(undefined1 *)(lVar5 + 0x3e4));
              }
            }
          }
        }
      }
    }
  }
  return;
}


