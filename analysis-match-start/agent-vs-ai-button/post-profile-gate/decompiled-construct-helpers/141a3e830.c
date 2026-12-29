// Entry: 141a3e830
// Requested addresses: 141a3e830
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a3e830(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  char cVar3;
  int iVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong lVar7;
  undefined8 *puVar8;
  uint uVar9;
  ulonglong uVar10;
  undefined8 *puVar11;
  ulonglong uVar12;
  uint uVar13;
  bool bVar14;
  longlong alStack_c8 [2];
  undefined8 uStack_b8;
  longlong *plStack_b0;
  undefined8 *puStack_98;
  int iStack_90;
  longlong lStack_88;
  longlong lStack_78;
  longlong lStack_68;
  longlong lStack_48;
  longlong lStack_38;
  longlong lStack_28;
  
  uVar10 = 1;
  uVar13 = 0;
  lVar5 = func_0x0001414e1470();
  if (lVar5 + 0x28 != 0) {
    uVar6 = func_0x0001414e1470(param_1);
    cVar3 = func_0x0001414edd80(lVar5 + 0x28,uVar6);
    if (cVar3 == '\0') {
      lVar7 = func_0x0001414e1470(param_1);
      uVar9 = *(int *)(lVar7 + 0x68) - 1;
      uVar13 = *(uint *)(lVar5 + 0x50);
      if (((int)uVar13 < 2) && (uVar13 = uVar9 & 0xff, 1 < (int)uVar9)) {
        uVar13 = 1;
      }
    }
  }
  lVar5 = func_0x0001414e1470(param_1);
  if (*(longlong *)(lVar5 + 0x28) == -1) {
    puVar11 = *(undefined8 **)(param_1 + 0x2b0);
    puVar8 = puVar11 + *(int *)(param_1 + 0x2b8);
    for (; puVar11 != puVar8; puVar11 = puVar11 + 1) {
      FUN_141a2aba0(*puVar11);
    }
    uVar6 = thunk_FUN_14153d080(param_1);
    lVar5 = FUN_140b1c200(uVar6);
    uVar6 = FUN_14198e410(lVar5,alStack_c8);
    FUN_141a2fb00(**(undefined8 **)(param_1 + 0x2b0),uVar6);
    FUN_141ca4cc0(&uStack_b8,lVar5 + 0x48);
    FUN_141ba8c70(**(undefined8 **)(param_1 + 0x2b0),&uStack_b8);
    if (plStack_b0 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_b0 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_b0)(plStack_b0);
        LOCK();
        piVar2 = (int *)((longlong)plStack_b0 + 0xc);
        iVar4 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plStack_b0 + 8))(plStack_b0,1);
        }
      }
    }
  }
  else {
    lVar7 = func_0x0001414e1470(param_1);
    lVar5 = *(longlong *)(lVar7 + 0x48);
    lVar7 = (longlong)*(int *)(lVar7 + 0x50) * 0x80 + lVar5;
    for (; lVar5 != lVar7; lVar5 = lVar5 + 0x80) {
      FUN_141574360(&puStack_98,lVar5);
      uVar6 = thunk_FUN_14153d080(param_1);
      puVar8 = (undefined8 *)FUN_141534060(uVar6,alStack_c8);
      iVar4 = *(int *)(puVar8 + 1);
      if (iVar4 == iStack_90) {
        if (iVar4 < 2) {
          bVar14 = true;
        }
        else {
          iVar4 = FUN_141c73aa0(*puVar8,puStack_98);
          bVar14 = iVar4 == 0;
        }
      }
      else {
        bVar14 = iStack_90 + iVar4 == 1;
      }
      if (alStack_c8[0] != 0) {
        FUN_141ca4720();
      }
      if (bVar14) {
        FUN_141a341b0(**(undefined8 **)(param_1 + 0x2b0),&puStack_98);
      }
      else {
        if ((int)uVar10 < *(int *)(param_1 + 0x2b8)) {
          FUN_141a341b0(*(undefined8 *)(*(longlong *)(param_1 + 0x2b0) + uVar10 * 8),&puStack_98);
        }
        uVar10 = (ulonglong)(byte)((char)uVar10 + 1);
      }
      if (lStack_28 != 0) {
        FUN_141ca4720();
      }
      if (lStack_38 != 0) {
        FUN_141ca4720();
      }
      if (lStack_48 != 0) {
        FUN_141ca4720();
      }
      if (lStack_68 != 0) {
        FUN_141ca4720();
      }
      if (lStack_78 != 0) {
        FUN_141ca4720();
      }
      if (lStack_88 != 0) {
        FUN_141ca4720();
      }
      if (puStack_98 != (undefined8 *)0x0) {
        FUN_141ca4720();
      }
    }
    iVar4 = *(int *)(param_1 + 0x2b8);
    if ((int)uVar10 < iVar4) {
      uVar12 = uVar10;
      do {
        if ((-1 < (longlong)uVar12) && ((int)uVar10 < iVar4)) {
          FUN_141a2aba0(*(undefined8 *)(*(longlong *)(param_1 + 0x2b0) + uVar12 * 8));
          iVar4 = *(int *)(param_1 + 0x2b8);
        }
        uVar9 = (int)uVar10 + 1;
        uVar10 = (ulonglong)uVar9;
        uVar12 = uVar12 + 1;
      } while ((int)uVar9 < iVar4);
    }
  }
  if (((char)uVar13 != '\0') && ((int)(uVar13 & 0xff) < *(int *)(param_1 + 0x2b8))) {
    uVar6 = func_0x0001414e1470(param_1);
    cVar3 = FUN_1414ee4d0(uVar6);
    FUN_141a38bc0(*(undefined8 *)(*(longlong *)(param_1 + 0x2b0) + (ulonglong)(uVar13 & 0xff) * 8),
                  cVar3 == '\0');
  }
  if (*(longlong *)(param_1 + 0x2d0) != 0) {
    iVar4 = *(int *)(*(longlong *)(param_1 + 0x2d0) + 0xc);
    if (iVar4 < _DAT_1461958d4) {
      uVar9 = iVar4 >> 0x1f & 0xffff;
      uVar13 = iVar4 + uVar9;
      lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar13 >> 0x10) * 8) +
              (longlong)(int)((uVar13 & 0xffff) - uVar9) * 0x18;
    }
    else {
      lVar5 = 0;
    }
    if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) {
      uVar6 = FUN_1414e04a0(param_1);
      FUN_1414ee2e0(uVar6);
    }
  }
  return;
}


