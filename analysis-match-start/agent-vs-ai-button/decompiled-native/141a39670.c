// Entry: 141a39670
// Requested addresses: 141a39670
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a39670(longlong param_1,byte param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  char cVar4;
  uint uVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong lVar8;
  longlong lVar9;
  uint uVar10;
  undefined1 *puVar11;
  ulonglong uVar12;
  byte bVar13;
  byte abStackX_8 [8];
  char acStackX_10 [8];
  undefined1 auStackX_18 [16];
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  
  acStackX_10[0] = '\0';
  abStackX_8[0] = param_2;
  FUN_141a06350(param_1,abStackX_8,acStackX_10);
  lVar6 = FUN_1419f9b10(param_1);
  if (((lVar6 != 0) && (*(char *)(lVar6 + 0x301) == '\x02')) &&
     (lVar6 = func_0x0001414e1470(param_1), *(longlong *)(lVar6 + 0x28) != -1)) {
    uVar7 = func_0x0001414e1470(param_1);
    cVar4 = FUN_1414ee360(uVar7);
    auStackX_18[0] = 0;
    if (cVar4 == '\0') {
      auStackX_18[0] = 9;
    }
    FUN_141a34370(param_1,auStackX_18,1);
  }
  FUN_141c89bc0(auStack_48);
  uVar7 = func_0x0001414e1470(param_1);
  puVar11 = auStack_48;
  cVar4 = FUN_1414d42e0(uVar7,puVar11);
  lVar6 = 0;
  if (cVar4 == '\0') {
LAB_141a39833:
    abStackX_8[0] = 0;
LAB_141a3983b:
    bVar13 = abStackX_8[0];
    lVar9 = FUN_14178ebb0(param_1);
    if (lVar9 != 0) {
      iVar2 = *(int *)(lVar9 + 0xc);
      if (iVar2 < _DAT_1461958d4) {
        uVar10 = iVar2 >> 0x1f & 0xffff;
        uVar5 = iVar2 + uVar10;
        puVar11 = (undefined1 *)(longlong)((int)uVar5 >> 0x10);
        lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)puVar11 * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
      }
      else {
        lVar8 = 0;
      }
      if (((((byte)((uint)*(undefined4 *)(lVar8 + 8) >> 0x1d) & 1) == 0) &&
          (*(char *)(lVar9 + 200) != '\0')) && (lVar9 = FUN_1419f9b10(param_1), lVar9 != 0)) {
        puVar11 = (undefined1 *)0x0;
        FUN_141a25a40(*(undefined8 *)(lVar9 + 0x350),0);
      }
    }
  }
  else {
    uVar7 = FUN_1414e04a0(param_1);
    cVar4 = FUN_1414ee2e0(uVar7);
    bVar13 = abStackX_8[0];
    if (cVar4 != '\0') goto LAB_141a39833;
    if (abStackX_8[0] == 0) goto LAB_141a3983b;
    lVar9 = *(longlong *)(param_1 + 0x310);
    if (lVar9 != 0) {
      iVar2 = *(int *)(lVar9 + 0xc);
      if (iVar2 < _DAT_1461958d4) {
        uVar10 = iVar2 >> 0x1f & 0xffff;
        uVar5 = iVar2 + uVar10;
        puVar11 = (undefined1 *)(longlong)((int)uVar5 >> 0x10);
        lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)puVar11 * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
      }
      else {
        lVar8 = 0;
      }
      if (((byte)((uint)*(undefined4 *)(lVar8 + 8) >> 0x1d) & 1) == 0) {
        FUN_141a2a2c0(lVar9);
        puVar11 = (undefined1 *)0x4;
        if (acStackX_10[0] != '\0') {
          puVar11 = (undefined1 *)0x1;
        }
        (**(code **)(**(longlong **)(param_1 + 0x310) + 0x280))
                  (*(longlong **)(param_1 + 0x310),puVar11);
      }
    }
    plVar3 = *(longlong **)(param_1 + 0x308);
    if (plVar3 != (longlong *)0x0) {
      iVar2 = *(int *)((longlong)plVar3 + 0xc);
      if (iVar2 < _DAT_1461958d4) {
        uVar10 = iVar2 >> 0x1f & 0xffff;
        uVar5 = iVar2 + uVar10;
        puVar11 = (undefined1 *)(longlong)((int)uVar5 >> 0x10);
        lVar9 = *(longlong *)(_DAT_1461958c0 + (longlong)puVar11 * 8) +
                (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
      }
      else {
        lVar9 = 0;
      }
      if (((byte)((uint)*(undefined4 *)(lVar9 + 8) >> 0x1d) & 1) == 0) {
        puVar11 = (undefined1 *)0x4;
        if (acStackX_10[0] != '\0') {
          puVar11 = (undefined1 *)0x1;
        }
        (**(code **)(*plVar3 + 0x280))(plVar3,puVar11);
      }
    }
  }
  if (*(longlong *)(param_1 + 0x300) != 0) {
    iVar2 = *(int *)(*(longlong *)(param_1 + 0x300) + 0xc);
    if (iVar2 < _DAT_1461958d4) {
      uVar10 = iVar2 >> 0x1f & 0xffff;
      uVar5 = iVar2 + uVar10;
      puVar11 = (undefined1 *)(longlong)((int)uVar5 >> 0x10);
      lVar6 = *(longlong *)(_DAT_1461958c0 + (longlong)puVar11 * 8) +
              (longlong)(int)((uVar5 & 0xffff) - uVar10) * 0x18;
    }
    if ((((byte)((uint)*(undefined4 *)(lVar6 + 8) >> 0x1d) & 1) == 0) &&
       (lVar6 = FUN_1419f9b10(param_1), lVar6 != 0)) {
      if (1 < (byte)(*(char *)(lVar6 + 0x301) - 0xcU)) {
        bVar13 = *(char *)(param_1 + 0x368) == '\0' & bVar13;
      }
      puVar11 = (undefined1 *)0x1;
      if (bVar13 != 0) {
        puVar11 = (undefined1 *)0x4;
      }
      (**(code **)(**(longlong **)(param_1 + 0x300) + 0x280))
                (*(longlong **)(param_1 + 0x300),puVar11);
    }
  }
  if (*(char *)(param_1 + 0x368) == '\0') goto LAB_141a39992;
  lVar6 = FUN_1419f9b10(param_1);
  if (lVar6 == 0) {
LAB_141a39987:
    uVar12 = (ulonglong)puVar11 & 0xffffffffffffff00;
  }
  else {
    cVar4 = *(char *)(lVar6 + 0x301);
    puVar11 = (undefined1 *)0x0;
    if (cVar4 != '\x01' && (cVar4 != '\v' && cVar4 != '\x02')) goto LAB_141a39987;
    uVar12 = 1;
  }
  FUN_141b81fe0(param_1,uVar12);
LAB_141a39992:
  if (plStack_40 != (longlong *)0x0) {
    LOCK();
    plVar3 = plStack_40 + 1;
    lVar6 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plStack_40)(plStack_40);
      LOCK();
      piVar1 = (int *)((longlong)plStack_40 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plStack_40 + 8))(plStack_40,1);
      }
    }
  }
  return;
}


