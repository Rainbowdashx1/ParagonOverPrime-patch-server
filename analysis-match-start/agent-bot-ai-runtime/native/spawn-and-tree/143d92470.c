// Entry: 143d92470
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_143d92470(longlong param_1,longlong param_2)

{
  ulonglong *puVar1;
  ulonglong *puVar2;
  longlong **pplVar3;
  uint uVar4;
  bool bVar5;
  ushort uVar6;
  char cVar7;
  longlong lVar8;
  longlong lVar9;
  longlong *plVar10;
  longlong lVar11;
  int iVar12;
  longlong lVar13;
  int iVar14;
  longlong *plVar15;
  ulonglong uStackX_18;
  undefined4 auStackX_20 [2];
  longlong alStack_a8 [2];
  longlong lStack_98;
  longlong lStack_90;
  ulonglong uStack_88;
  ulonglong uStack_80;
  ulonglong uStack_78;
  ulonglong uStack_70;
  longlong lStack_68;
  ulonglong uStack_60;
  byte bStack_58;
  undefined1 uStack_57;
  longlong *plStack_50;
  int iStack_48;
  
  if (((((*(longlong *)(param_2 + 0x38) != 0) && (*(longlong *)(param_1 + 0xb8) != 0)) &&
       (cVar7 = func_0x000143d8ce40(), cVar7 == '\0')) ||
      ((lVar8 = *(longlong *)(param_1 + 0xa8), lVar8 == 0 &&
       (lVar8 = FUN_1434d1aa0(param_1), lVar8 == 0)))) ||
     (lVar8 = *(longlong *)(lVar8 + 0x128), lVar8 == 0)) {
    return 0;
  }
  lVar9 = FUN_143e04f40();
  if (*(int *)(*(longlong *)(lVar8 + 0x10) + 0x38) < *(int *)(lVar9 + 0x38)) {
    return 0;
  }
  if (*(longlong *)
       (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8) !=
      lVar9 + 0x30) {
    return 0;
  }
  lVar8 = *(longlong *)(lVar8 + 0xa0);
  if (lVar8 == 0) {
    return 0;
  }
  iVar14 = *(int *)(param_1 + 0x110);
  if (iVar14 == 0) {
    lVar9 = 0;
  }
  else {
    lVar9 = *(longlong *)
             ((ulonglong)*(ushort *)(param_1 + 0x270) * 0x58 + 8 + *(longlong *)(param_1 + 0x108));
    if ((lVar9 != 0) && (plVar10 = *(longlong **)(lVar9 + 0x48), plVar10 != (longlong *)0x0)) {
      if ((iVar14 + -1 < 0) || (iVar14 <= iVar14 + -1)) {
        lVar13 = 0;
      }
      else {
        lVar13 = (ulonglong)*(ushort *)((longlong)plVar10 + 0x52) +
                 *(longlong *)((longlong)iVar14 * 0x58 + -0x28 + *(longlong *)(param_1 + 0x108));
      }
      iVar14 = 0;
      if (0 < (int)plVar10[0xc]) {
        plVar15 = (longlong *)plVar10[0xb];
        lVar11 = 0;
        do {
          if ((*plVar15 == lVar9) || (plVar15[1] == lVar9)) goto LAB_143d925a4;
          iVar14 = iVar14 + 1;
          lVar11 = lVar11 + 1;
          plVar15 = plVar15 + 6;
        } while (lVar11 < (int)plVar10[0xc]);
      }
      iVar14 = -2;
LAB_143d925a4:
      cVar7 = (**(code **)(*plVar10 + 0x2c8))(plVar10,param_1,lVar13,iVar14);
      if (cVar7 == '\0') {
        return 0;
      }
    }
  }
  alStack_a8[0] = 0;
  uStackX_18 = uStackX_18 & 0xffffffffffff0000;
  cVar7 = FUN_143d8da30(lVar8,param_2,alStack_a8,&uStackX_18);
  if (cVar7 == '\0') {
    return 0;
  }
  uStack_88 = 0;
  uStack_80 = 0;
  uStack_78 = 0;
  uStack_70 = 0;
  lStack_68 = 0;
  uStack_60 = 0;
  plStack_50 = (longlong *)0x0;
  iStack_48 = 0;
  bStack_58 = FUN_143d9a9d0(param_1,param_2,lVar9,*(int *)(param_1 + 0x110) + -1);
  lVar8 = alStack_a8[0];
  uVar6 = (ushort)uStackX_18;
  lStack_98 = alStack_a8[0];
  lVar9 = (ulonglong)bStack_58 * 0x38 + *(longlong *)(param_1 + 0x118);
  lStack_90 = 0;
  uStack_57 = 0;
  auStackX_20[0] = *(undefined4 *)(lVar9 + 0x30);
  uVar4 = *(uint *)(lVar9 + 0x28);
  if (uVar4 != (ushort)uStackX_18) {
    FUN_140d2b430(lVar9 + 0x20,(uint)(ushort)uStackX_18);
    *(longlong *)(lVar9 + 8) = lVar8;
  }
  FUN_140aec2d0(&lStack_68,lVar9 + 0x20);
  FUN_143d8b5f0(&lStack_98,param_1,lVar8,auStackX_20,uVar4 == uVar6);
  iVar14 = *(int *)(param_1 + 0x110);
  *(int *)(param_1 + 0x110) = iVar14 + 1;
  if (*(int *)(param_1 + 0x114) < iVar14 + 1) {
    FUN_140863e80(param_1 + 0x108,iVar14);
  }
  plVar15 = (longlong *)((longlong)iVar14 * 0x58 + *(longlong *)(param_1 + 0x108));
  plVar15[2] = 0;
  plVar15[3] = 0;
  plVar15[4] = 0;
  plVar15[5] = 0;
  puVar1 = (ulonglong *)(plVar15 + 2);
  plVar15[6] = 0;
  puVar2 = (ulonglong *)(plVar15 + 4);
  plVar15[7] = 0;
  plVar10 = plVar15 + 6;
  plVar15[9] = 0;
  pplVar3 = (longlong **)(plVar15 + 9);
  *(undefined4 *)(plVar15 + 10) = 0;
  *plVar15 = lStack_98;
  plVar15[1] = lStack_90;
  if (puVar1 != &uStack_88) {
    lVar8 = (longlong)(int)uStack_80;
    uStackX_18 = uStack_88;
    *(int *)(plVar15 + 3) = (int)uStack_80;
    if (((int)uStack_80 == 0) && (*(int *)((longlong)plVar15 + 0x1c) == 0)) {
      *(undefined4 *)((longlong)plVar15 + 0x1c) = 0;
    }
    else {
      FUN_140863300(puVar1,uStack_80 & 0xffffffff);
      func_0x0001443f7454(*puVar1,uStackX_18,lVar8 << 3);
    }
    lVar8 = alStack_a8[0];
  }
  if (puVar2 != &uStack_78) {
    lVar9 = (longlong)(int)uStack_70;
    uStackX_18 = uStack_78;
    *(int *)(plVar15 + 5) = (int)uStack_70;
    if (((int)uStack_70 == 0) && (*(int *)((longlong)plVar15 + 0x2c) == 0)) {
      *(undefined4 *)((longlong)plVar15 + 0x2c) = 0;
    }
    else {
      FUN_140813260(puVar2,uStack_70 & 0xffffffff);
      func_0x0001443f7454(*puVar2,uStackX_18,lVar9 << 4);
    }
  }
  lVar9 = lStack_68;
  if (plVar10 != &lStack_68) {
    lVar13 = (longlong)(int)uStack_60;
    *(int *)(plVar15 + 7) = (int)uStack_60;
    if (((int)uStack_60 == 0) && (*(int *)((longlong)plVar15 + 0x3c) == 0)) {
      *(undefined4 *)((longlong)plVar15 + 0x3c) = 0;
    }
    else {
      FUN_1408a2ef0(plVar10,uStack_60 & 0xffffffff);
      func_0x0001443f7454(*plVar10,lVar9,lVar13);
    }
  }
  *(byte *)(plVar15 + 8) = bStack_58;
  *(undefined1 *)((longlong)plVar15 + 0x41) = uStack_57;
  if (&plStack_50 != pplVar3) {
    if ((iStack_48 == 0) || (plStack_50 == (longlong *)0x0)) {
      if (((int)plVar15[10] != 0) && (plVar10 = *pplVar3, plVar10 != (longlong *)0x0)) {
        (**(code **)*plVar10)(plVar10,0);
        if (*pplVar3 != (longlong *)0x0) {
          plVar10 = (longlong *)FUN_141cb53c0(*pplVar3,0,0);
          *pplVar3 = plVar10;
        }
        *(undefined4 *)(plVar15 + 10) = 0;
      }
    }
    else {
      (**(code **)(*plStack_50 + 0x40))(plStack_50,pplVar3);
    }
  }
  iVar14 = 0;
  *(short *)(param_1 + 0x270) = *(short *)(param_1 + 0x110) + -1;
  if (0 < *(int *)(lVar8 + 0x70)) {
    lVar9 = 0;
    do {
      plVar10 = *(longlong **)(lVar9 + *(longlong *)(lVar8 + 0x68));
      lVar8 = (ulonglong)*(ushort *)((longlong)plVar10 + 0x52) +
              *(longlong *)
               ((ulonglong)*(ushort *)(param_1 + 0x270) * 0x58 + 0x30 +
               *(longlong *)(param_1 + 0x108));
      FUN_143d8efc0(plVar10,param_1 + 0x138);
      lVar13 = (ulonglong)*(ushort *)(param_1 + 0x270) * 0x58 + *(longlong *)(param_1 + 0x108);
      iVar12 = *(int *)(lVar13 + 0x18);
      *(int *)(lVar13 + 0x18) = iVar12 + 1;
      if (*(int *)(lVar13 + 0x1c) < iVar12 + 1) {
        FUN_1408133f0(lVar13 + 0x10,iVar12);
      }
      *(longlong **)(*(longlong *)(lVar13 + 0x10) + (longlong)iVar12 * 8) = plVar10;
      if ((*(byte *)(plVar10 + 0xb) & 1) != 0) {
        if ((*(byte *)((longlong)plVar10 + 0x55) & 4) != 0) {
          plVar10 = (longlong *)FUN_143d896e0(plVar10,param_1,lVar8);
        }
        if (plVar10 != (longlong *)0x0) {
          (**(code **)(*plVar10 + 0x2c0))(plVar10,param_1,lVar8);
        }
      }
      iVar14 = iVar14 + 1;
      lVar9 = lVar9 + 8;
      lVar8 = alStack_a8[0];
    } while (iVar14 < *(int *)(alStack_a8[0] + 0x70));
  }
  bVar5 = false;
  _DAT_145eaf4c4 = _DAT_145eaf4c4 + 1;
  lVar9 = (longlong)(_DAT_145eaf4b8 + -1);
  if (-1 < _DAT_145eaf4b8 + -1) {
    lVar13 = lVar9 << 4;
    bVar5 = false;
    do {
      if (((*(int *)(lVar13 + 8 + _DAT_145eaf4b0) == 0) ||
          (plVar10 = *(longlong **)(lVar13 + _DAT_145eaf4b0), plVar10 == (longlong *)0x0)) ||
         (cVar7 = (**(code **)(*plVar10 + 0x50))(plVar10,param_1,param_2), cVar7 == '\0')) {
        bVar5 = true;
      }
      lVar13 = lVar13 + -0x10;
      lVar9 = lVar9 + -1;
    } while (-1 < lVar9);
  }
  iVar14 = _DAT_145eaf4b8;
  _DAT_145eaf4c4 = _DAT_145eaf4c4 + -1;
  if ((bVar5) && (_DAT_145eaf4c4 < 1)) {
    iVar12 = 0;
    if (0 < _DAT_145eaf4b8) {
      lVar9 = 0;
      do {
        if (((*(int *)(lVar9 + 8 + _DAT_145eaf4b0) == 0) ||
            (*(longlong **)(lVar9 + _DAT_145eaf4b0) == (longlong *)0x0)) ||
           (cVar7 = (**(code **)(**(longlong **)(lVar9 + _DAT_145eaf4b0) + 0x28))(), cVar7 != '\0'))
        {
          FUN_140812ec0(&DAT_145eaf4b0,iVar12,1,1);
        }
        else {
          iVar12 = iVar12 + 1;
          lVar9 = lVar9 + 0x10;
        }
      } while (iVar12 < _DAT_145eaf4b8);
    }
    _DAT_145eaf4c0 = _DAT_145eaf4b8 * 2;
    if (_DAT_145eaf4c0 < 3) {
      _DAT_145eaf4c0 = 2;
    }
    if ((_DAT_145eaf4c0 < iVar14) && (_DAT_145eaf4bc != _DAT_145eaf4b8)) {
      FUN_140813b30(&DAT_145eaf4b0);
    }
  }
  FUN_143d94000(param_1,lVar8,*(undefined2 *)(param_1 + 0x270),lVar8,0,3,1);
  if (iStack_48 != 0) {
    if (plStack_50 == (longlong *)0x0) goto LAB_143d92ad6;
    (**(code **)*plStack_50)(plStack_50,0);
    if (plStack_50 != (longlong *)0x0) {
      plStack_50 = (longlong *)FUN_141cb53c0(plStack_50,0,0);
    }
    iStack_48 = 0;
  }
  if (plStack_50 != (longlong *)0x0) {
    FUN_141ca4720(plStack_50);
  }
LAB_143d92ad6:
  if (lStack_68 != 0) {
    FUN_141ca4720();
  }
  if (uStack_78 != 0) {
    FUN_141ca4720();
  }
  if (uStack_88 != 0) {
    FUN_141ca4720();
  }
  return 1;
}


