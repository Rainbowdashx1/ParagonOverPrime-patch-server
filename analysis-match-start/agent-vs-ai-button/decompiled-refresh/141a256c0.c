// Entry: 141a256c0
// Requested addresses: 141a256c0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a256c0(longlong param_1,uint param_2)

{
  int *piVar1;
  char cVar2;
  int iVar3;
  longlong *plVar4;
  char cVar5;
  uint uVar6;
  undefined8 uVar7;
  longlong lVar8;
  longlong lVar9;
  undefined **ppuVar10;
  uint uVar11;
  byte bVar12;
  char cVar13;
  undefined1 auStack_108 [32];
  undefined1 auStack_e8 [8];
  undefined1 auStack_e0 [8];
  longlong *plStack_d8;
  undefined *puStack_c8;
  undefined8 uStack_c0;
  undefined **ppuStack_b8;
  undefined8 uStack_b0;
  undefined *puStack_a8;
  undefined8 uStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined *puStack_88;
  undefined8 uStack_80;
  undefined **ppuStack_78;
  undefined8 uStack_70;
  undefined *puStack_68;
  longlong lStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  ulonglong uStack_48;
  
  uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_108;
  bVar12 = (byte)param_2;
  if ((8 < bVar12) || ((0x1c9U >> (param_2 & 0x1f) & 1) == 0)) goto LAB_141a25a0f;
  FUN_141c89bc0(auStack_e0);
  uVar7 = FUN_1414e04a0(param_1);
  cVar5 = FUN_1414ee2e0(uVar7);
  if (cVar5 == '\0') {
    uVar7 = func_0x0001414e1470(param_1);
    cVar5 = FUN_1414d42e0(uVar7,auStack_e0);
    if (cVar5 == '\0') goto LAB_141a25747;
    cVar5 = '\x01';
  }
  else {
LAB_141a25747:
    cVar5 = '\0';
  }
  lVar8 = FUN_1414df2a0(param_1);
  cVar2 = *(char *)(lVar8 + 0x4a);
  cVar13 = '\0';
  if (cVar2 == '\x02') {
    cVar13 = cVar5;
  }
  lVar8 = FUN_1414e04a0(param_1);
  if (*(longlong *)(lVar8 + 0x140) != 0) {
    uVar7 = func_0x0001414e1470(param_1);
    FUN_1414d42e0(uVar7,auStack_e0);
  }
  lVar8 = func_0x0001414e1470(param_1);
  lVar8 = *(longlong *)(lVar8 + 0x28);
  uVar7 = FUN_1414e04a0(param_1);
  cVar5 = FUN_1414ee2e0(uVar7);
  if (bVar12 == 0) {
    FUN_141a39580(param_1,cVar5 == '\0');
    plVar4 = *(longlong **)(param_1 + 0x2d0);
    if (plVar4 == (longlong *)0x0) {
LAB_141a2582b:
      if (lVar8 == -1) goto LAB_141a2585b;
    }
    else {
      iVar3 = *(int *)((longlong)plVar4 + 0xc);
      if (iVar3 < _DAT_1461958d4) {
        uVar11 = iVar3 >> 0x1f & 0xffff;
        uVar6 = iVar3 + uVar11;
        lVar9 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar6 >> 0x10) * 8) +
                (longlong)(int)((uVar6 & 0xffff) - uVar11) * 0x18;
      }
      else {
        lVar9 = 0;
      }
      if ((*(uint *)(lVar9 + 8) >> 0x1d & 1) != 0) goto LAB_141a2582b;
      if ((lVar8 == -1) || (cVar5 != '\0')) {
        (**(code **)(*plVar4 + 0x280))(plVar4,1);
        goto LAB_141a2582b;
      }
    }
    uVar7 = func_0x0001414e1470(param_1);
    lVar9 = FUN_1414e0a30(uVar7);
    if ((lVar9 == 0) || (*(char *)(lVar9 + 0x4d) != '\0')) goto LAB_141a2585b;
    FUN_141a06710(param_1,0,1);
  }
  else {
LAB_141a2585b:
    if (cVar13 == '\0') {
      FUN_141a3b130(param_1,0,0);
      if (*(char *)(param_1 + 0x349) == '\0') {
        if (cVar2 != '\x02') goto LAB_141a259c4;
      }
      else if (cVar2 == '\x02') {
        auStack_e8[0] = 0;
        auStack_e8[0] = FUN_141a061f0(param_1,auStack_e8);
        FUN_141b82220(param_1,auStack_e8[0],0);
      }
      else {
LAB_141a259c4:
        (**(code **)(**(longlong **)(param_1 + 0x2c8) + 0x280))(*(longlong **)(param_1 + 0x2c8),1);
      }
    }
    else if (bVar12 == 7) {
      if (lVar8 == -1) {
        FUN_141a3b130(param_1,1);
      }
      else {
        FUN_141a06710(param_1,0,cVar13);
      }
    }
    else if ((*(char *)(param_1 + 0x349) == '\0') || (cVar2 != '\x02')) {
      FUN_141a3b130(param_1,1);
      ppuStack_b8 = (undefined **)0x0;
      uStack_a0 = param_1;
      puStack_a8 = &UNK_144bebf88;
      puStack_c8 = &UNK_141a05090;
      lVar8 = *(longlong *)(param_1 + 0x2c0);
      ppuVar10 = (undefined **)(lVar8 + 0x2a0);
      if (ppuVar10 != &puStack_c8) {
        puStack_c8 = *ppuVar10;
        uStack_80 = *(undefined8 *)(lVar8 + 0x2a8);
        puStack_88 = puStack_c8;
        ppuStack_b8 = *(undefined ***)(lVar8 + 0x2b0);
        uStack_70 = *(undefined8 *)(lVar8 + 0x2b8);
        ppuStack_78 = ppuStack_b8;
        puStack_68 = *(undefined **)(lVar8 + 0x2c0);
        lStack_60 = *(longlong *)(lVar8 + 0x2c8);
        uStack_58 = *(undefined8 *)(lVar8 + 0x2d0);
        uStack_50 = *(undefined8 *)(lVar8 + 0x2d8);
        *ppuVar10 = &UNK_141a05090;
        *(undefined8 *)(lVar8 + 0x2a8) = uStack_c0;
        *(undefined8 *)(lVar8 + 0x2b0) = 0;
        *(undefined8 *)(lVar8 + 0x2b8) = uStack_b0;
        uStack_a0._0_4_ = (undefined4)param_1;
        uStack_a0._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
        *(undefined4 *)(lVar8 + 0x2c0) = 0x44bebf88;
        *(undefined4 *)(lVar8 + 0x2c4) = 1;
        *(undefined4 *)(lVar8 + 0x2c8) = (undefined4)uStack_a0;
        *(undefined4 *)(lVar8 + 0x2cc) = uStack_a0._4_4_;
        *(undefined8 *)(lVar8 + 0x2d0) = uStack_98;
        *(undefined8 *)(lVar8 + 0x2d8) = uStack_90;
        puStack_a8 = puStack_68;
        uStack_a0 = lStack_60;
        uStack_98 = uStack_58;
        uStack_90 = uStack_50;
        uStack_c0 = uStack_80;
        uStack_b0 = uStack_70;
      }
      if (puStack_c8 != (undefined *)0x0) {
        ppuVar10 = &puStack_a8;
        if (ppuStack_b8 != (undefined **)0x0) {
          ppuVar10 = ppuStack_b8;
        }
        (**(code **)(*ppuVar10 + 0x10))();
      }
    }
    else {
      auStack_e8[0] = 1;
      auStack_e8[0] = FUN_141a061f0(param_1,auStack_e8);
      FUN_141b82220(param_1,auStack_e8[0],0);
    }
  }
  if (plStack_d8 != (longlong *)0x0) {
    LOCK();
    plVar4 = plStack_d8 + 1;
    lVar8 = *plVar4;
    *(int *)plVar4 = (int)*plVar4 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_d8)(plStack_d8);
      LOCK();
      piVar1 = (int *)((longlong)plStack_d8 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plStack_d8 + 8))(plStack_d8,1);
      }
    }
  }
LAB_141a25a0f:
  FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_108);
  return;
}


