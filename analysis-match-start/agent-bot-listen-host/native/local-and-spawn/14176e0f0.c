// Entry: 14176e0f0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14176e0f0(longlong param_1)

{
  int iVar1;
  longlong *plVar2;
  uint uVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  uint uVar7;
  undefined8 unaff_RDI;
  
  lVar6 = *(longlong *)(param_1 + 0x228);
  if (lVar6 != 0) {
    lVar5 = FUN_141aef960();
    if (((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8)
         == lVar5 + 0x30)) && (*(char *)(lVar6 + 0x459) != '\0')) {
      lVar6 = func_0x000143873ad0(param_1);
      if (lVar6 == 0) {
        return;
      }
      lVar5 = FUN_141b9e190();
      if (*(int *)(*(longlong *)(lVar6 + 0x10) + 0x38) < *(int *)(lVar5 + 0x38)) {
        return;
      }
      if (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8
           ) != lVar5 + 0x30) {
        return;
      }
      iVar1 = *(int *)(lVar6 + 0xc);
      if (iVar1 < _DAT_1461958d4) {
        uVar7 = iVar1 >> 0x1f & 0xffff;
        uVar3 = iVar1 + uVar7;
        lVar6 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                (longlong)(int)((uVar3 & 0xffff) - uVar7) * 0x18;
      }
      else {
        lVar6 = 0;
      }
      if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) != 0) {
        return;
      }
      lVar6 = *(longlong *)(param_1 + 0x730);
      plVar2 = *(longlong **)(lVar6 + 0x120);
      *(undefined1 *)(lVar6 + 0x108) = 0;
      if (plVar2 != (longlong *)0x0) {
        iVar1 = *(int *)((longlong)plVar2 + 0xc);
        if (iVar1 < _DAT_1461958d4) {
          uVar7 = iVar1 >> 0x1f & 0xffff;
          uVar3 = iVar1 + uVar7;
          lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                  (longlong)(int)((uVar3 & 0xffff) - uVar7) * 0x18;
        }
        else {
          lVar5 = 0;
        }
        if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) {
          (**(code **)(*plVar2 + 0x290))(plVar2);
        }
      }
      lVar5 = *(longlong *)(lVar6 + 0x110);
      if (lVar5 != 0) {
        iVar1 = *(int *)(lVar5 + 0xc);
        if (iVar1 < _DAT_1461958d4) {
          uVar7 = iVar1 >> 0x1f & 0xffff;
          uVar3 = iVar1 + uVar7;
          lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                  (longlong)(int)((uVar3 & 0xffff) - uVar7) * 0x18;
        }
        else {
          lVar4 = 0;
        }
        if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
          FUN_14338e970(lVar5,0,1,lVar5,unaff_RDI);
        }
      }
      *(undefined8 *)(lVar6 + 0x110) = 0;
      *(undefined8 *)(lVar6 + 0x118) = 0;
      return;
    }
  }
  FUN_141ae0db0(param_1);
  return;
}


