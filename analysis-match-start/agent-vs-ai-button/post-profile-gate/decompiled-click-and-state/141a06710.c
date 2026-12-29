// Entry: 141a06710
// Requested addresses: 141a06710
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a06710(longlong *param_1,char param_2,byte param_3)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  bool bVar4;
  bool bVar5;
  char cVar6;
  byte bVar7;
  byte bVar8;
  undefined1 uVar9;
  char cVar10;
  byte bVar11;
  uint uVar12;
  undefined4 uVar13;
  longlong lVar14;
  undefined8 uVar15;
  longlong lVar16;
  undefined **ppuVar17;
  uint uVar18;
  undefined1 auStackX_18 [8];
  undefined1 auStackX_20 [8];
  undefined1 auStack_158 [32];
  undefined1 uStack_138;
  undefined4 uStack_130;
  byte abStack_128 [8];
  undefined1 auStack_120 [8];
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined1 auStack_108 [8];
  longlong *plStack_100;
  undefined8 *puStack_e8;
  int iStack_e0;
  undefined1 auStack_d8 [8];
  undefined8 uStack_d0;
  undefined *puStack_c8;
  undefined **ppuStack_b8;
  undefined *puStack_a8;
  undefined8 uStack_a0;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined *puStack_88;
  undefined **ppuStack_78;
  undefined *puStack_68;
  undefined8 uStack_60;
  undefined4 uStack_58;
  undefined4 uStack_54;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  ulonglong uStack_48;
  undefined1 *puStack_40;
  
  puStack_40 = (undefined1 *)0x141a0672d;
  lVar14 = FUN_1414df2a0();
  bVar8 = *(byte *)(lVar14 + 0x4b);
  if ((0x14 < bVar8) || ((0x188800U >> (bVar8 & 0x1f) & 1) == 0)) {
    if (bVar8 != 1) {
      return;
    }
    uStack_48 = _DAT_146061e68 ^ (ulonglong)auStack_158;
    abStack_128[1] = 0;
    abStack_128[0] = param_3;
    FUN_141a06350(param_1,abStack_128,abStack_128 + 1);
    FUN_141c89bc0(auStack_108);
    uVar15 = func_0x0001414e1470(param_1);
    cVar6 = FUN_1414d42e0(uVar15,auStack_108);
    if (cVar6 == '\0') {
      FUN_141a664c0();
      uVar15 = func_0x00014153d070(param_1);
      FUN_14152edc0(uVar15);
      uVar15 = func_0x0001414e1470(param_1);
      FUN_1414d42e0(uVar15,auStack_108);
      param_3 = 0;
    }
    else {
      lVar14 = FUN_1414df2a0(param_1);
      bVar8 = abStack_128[0];
      if (*(char *)(lVar14 + 0x4e) == '\0') {
        if (abStack_128[0] != 0) {
          uVar15 = FUN_1414e04a0(param_1);
          cVar6 = FUN_1414ee2e0(uVar15);
          if (((cVar6 == '\0') &&
              (lVar14 = func_0x000141445db0(param_1), *(char *)(lVar14 + 0x1f1) == '\0')) &&
             (*(char *)((longlong)param_1 + 0x349) == '\0')) {
            FUN_141b82270(param_1,1);
            if (param_1[0x60] != 0) {
              iVar2 = *(int *)(param_1[0x60] + 0xc);
              if (iVar2 < _DAT_1461958d4) {
                uVar18 = iVar2 >> 0x1f & 0xffff;
                uVar12 = iVar2 + uVar18;
                lVar14 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar12 >> 0x10) * 8) +
                         (longlong)(int)((uVar12 & 0xffff) - uVar18) * 0x18;
              }
              else {
                lVar14 = 0;
              }
              if ((*(uint *)(lVar14 + 8) >> 0x1d & 1) == 0) {
                lVar14 = FUN_1419f9b10(param_1);
                if (lVar14 != 0) {
                  bVar7 = bVar8;
                  if (1 < (byte)(*(char *)(lVar14 + 0x301) - 0xcU)) {
                    bVar7 = (char)param_1[0x6d] == '\0' & bVar8;
                  }
                  uVar13 = 1;
                  if (bVar7 != 0) {
                    uVar13 = 4;
                  }
                  (**(code **)(*(longlong *)param_1[0x60] + 0x280))
                            ((longlong *)param_1[0x60],uVar13);
                }
                lVar14 = FUN_1414df2a0(param_1);
                if ((*(char *)(lVar14 + 0x4b) == '\x0f') &&
                   (lVar14 = func_0x0001414e1470(param_1), *(longlong *)(lVar14 + 0x28) != -1)) {
                  bVar7 = FUN_141a05c30(param_1,abStack_128);
                  lVar14 = func_0x0001414e1470(param_1);
                  bVar11 = func_0x0001414ed100(lVar14 + 0x28);
                  if ((bVar11 & bVar7) == 0) {
                    uVar15 = func_0x0001414e1470(param_1);
                    cVar6 = FUN_1414ee360(uVar15);
                    if (cVar6 != '\0') {
                      FUN_1415afe00(param_1[0x58],3);
                      FUN_141b14180(param_1[0x58],1);
                      *(undefined1 *)(param_1[0x58] + 0x301) = 0;
                      goto LAB_141a3b576;
                    }
                  }
                }
                lVar14 = FUN_1419f9b10(param_1);
                if (lVar14 != 0) {
                  cVar6 = *(char *)(lVar14 + 0x301);
                  lVar14 = func_0x0001414e1470(param_1);
                  if (*(longlong *)(lVar14 + 0x28) != -1) {
                    uVar15 = func_0x0001414e1470(param_1);
                    cVar10 = FUN_1414ee360(uVar15);
                    if (cVar6 == '\x02') {
                      lVar14 = FUN_1414df2a0(param_1);
                      cVar6 = *(char *)(lVar14 + 0x4b);
                      if (cVar10 != '\0') {
                        lVar14 = func_0x0001414e1470(param_1);
                        bVar8 = func_0x0001414ed100(lVar14 + 0x28);
                        if (cVar6 == '\x0f') {
                          bVar7 = FUN_141a05c30(param_1,auStack_120);
                          bVar8 = bVar8 & bVar7;
                        }
                      }
                    }
                  }
                }
                if (bVar8 != 0) {
                  uStack_110 = 0;
                  FUN_141f88ac0(&uStack_118,param_1[0x58]);
                  ppuStack_78 = (undefined **)0x0;
                  uStack_60 = uStack_118;
                  puStack_68 = &UNK_144bebf88;
                  puStack_88 = &UNK_141a04fe0;
                  lVar14 = (**(code **)(*param_1 + 0x160))(param_1);
                  if (*(longlong *)(lVar14 + 0x180) == 0) {
                    uVar15 = *(undefined8 *)(lVar14 + 0x368);
                  }
                  else {
                    uVar15 = *(undefined8 *)(*(longlong *)(lVar14 + 0x180) + 0xd0);
                  }
                  puStack_e8 = (undefined8 *)0x0;
                  iStack_e0 = 0;
                  FUN_141f88ac0(auStack_d8,0);
                  uStack_d0 = 0;
                  puStack_c8 = puStack_88;
                  ppuStack_b8 = ppuStack_78;
                  ppuStack_78 = (undefined **)0x0;
                  puStack_a8 = puStack_68;
                  uStack_a0 = uStack_60;
                  uStack_98 = uStack_58;
                  uStack_94 = uStack_54;
                  uStack_90 = uStack_50;
                  uStack_8c = uStack_4c;
                  puStack_88 = (undefined *)0x0;
                  uStack_130 = 0xbf800000;
                  uStack_138 = 0;
                  FUN_1439f21d0(uVar15,&uStack_110,&puStack_e8,0x3e4ccccd);
                  if (puStack_c8 != (undefined *)0x0) {
                    ppuVar17 = &puStack_a8;
                    if (ppuStack_b8 != (undefined **)0x0) {
                      ppuVar17 = ppuStack_b8;
                    }
                    (**(code **)(*ppuVar17 + 0x10))();
                  }
                  if ((iStack_e0 != 0) && (puStack_e8 != (undefined8 *)0x0)) {
                    (**(code **)*puStack_e8)(puStack_e8,0);
                    if (puStack_e8 != (undefined8 *)0x0) {
                      puStack_e8 = (undefined8 *)FUN_141cb53c0(puStack_e8,0,0);
                    }
                    iStack_e0 = 0;
                  }
                  if ((iStack_e0 != 0) && (puStack_e8 != (undefined8 *)0x0)) {
                    (**(code **)*puStack_e8)(puStack_e8,0);
                    if (puStack_e8 != (undefined8 *)0x0) {
                      puStack_e8 = (undefined8 *)FUN_141cb53c0(puStack_e8,0,0);
                    }
                    iStack_e0 = 0;
                  }
                  if (puStack_e8 != (undefined8 *)0x0) {
                    FUN_141ca4720();
                  }
                  if (puStack_88 != (undefined *)0x0) {
                    ppuVar17 = &puStack_68;
                    if (ppuStack_78 != (undefined **)0x0) {
                      ppuVar17 = ppuStack_78;
                    }
                    (**(code **)(*ppuVar17 + 0x10))();
                  }
                }
              }
            }
          }
          goto LAB_141a3b576;
        }
      }
      else {
        param_3 = 0;
      }
    }
    FUN_141b82270(param_1,0,param_3);
LAB_141a3b576:
    if (plStack_100 != (longlong *)0x0) {
      LOCK();
      plVar3 = plStack_100 + 1;
      lVar14 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar14 == 1) {
        (**(code **)*plStack_100)(plStack_100);
        LOCK();
        piVar1 = (int *)((longlong)plStack_100 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plStack_100 + 8))(plStack_100,1);
        }
      }
    }
    FUN_1443f1b00(uStack_48 ^ (ulonglong)auStack_158);
    return;
  }
  puStack_40 = (undefined1 *)0x141a06751;
  lVar14 = func_0x0001414e1470(param_1);
  if (*(longlong *)(lVar14 + 0x28) == -1) {
    return;
  }
  puStack_40 = (undefined1 *)0x141a06769;
  uVar15 = func_0x0001414e1470(param_1);
  puStack_40 = (undefined1 *)0x141a06771;
  cVar6 = FUN_1414ee360(uVar15);
  if (cVar6 != '\0') {
    puStack_40 = (undefined1 *)0x141a06781;
    lVar14 = func_0x0001414e1470(param_1);
    puStack_40 = (undefined1 *)0x141a0678a;
    bVar7 = func_0x0001414ed100(lVar14 + 0x28);
    if (bVar8 == 0xf) {
      puStack_40 = (undefined1 *)0x141a067a0;
      bVar8 = FUN_141a05c30(param_1,auStackX_18);
      bVar7 = bVar7 & bVar8;
    }
    uVar15 = 3;
    if (bVar7 != 0) {
      uVar15 = 0;
    }
    puStack_40 = (undefined1 *)0x141a067ba;
    FUN_1415afe00(param_1[0x58],uVar15);
    puStack_40 = (undefined1 *)0x141a067cc;
    FUN_141b14180(param_1[0x58],bVar7 ^ 1);
    *(byte *)(param_1[0x58] + 0x301) = bVar7;
    if (*(char *)((longlong)param_1 + 0x349) != '\0') {
      auStackX_20[0] = 0;
      puStack_40 = (undefined1 *)0x141a067f4;
      uVar9 = FUN_141a061f0(param_1,auStackX_20);
      puStack_40 = (undefined1 *)0x141a06802;
      FUN_141b82220(param_1,uVar9,0);
      *(undefined1 *)((longlong)param_1 + 0x349) = 0;
    }
    auStackX_20[0] = 8;
    puStack_40 = (undefined1 *)0x141a0681e;
    FUN_141a34370(param_1,auStackX_20,1);
    if (param_2 == '\x05') {
      return;
    }
    puStack_40 = &LAB_141a06834;
    FUN_141a3b130(param_1,param_3,bVar7);
    return;
  }
  puStack_40 = (undefined1 *)0x141a0684c;
  uVar15 = func_0x0001414e1470(param_1);
  puStack_40 = (undefined1 *)0x141a06854;
  lVar14 = FUN_1414e0a30(uVar15);
  if (lVar14 == 0) {
    return;
  }
  puStack_40 = (undefined1 *)0x141a0686a;
  FUN_1415afe00(param_1[0x58],0);
  puStack_40 = (undefined1 *)0x141a06878;
  FUN_141b14180(param_1[0x58],0);
  *(undefined1 *)(param_1[0x58] + 0x301) = 1;
  puStack_40 = (undefined1 *)0x141a0688e;
  FUN_141a3edf0(param_1);
  puStack_40 = (undefined1 *)0x141a06896;
  lVar16 = func_0x0001414e1470(param_1);
  bVar8 = *(byte *)(lVar16 + 0xc2);
  puStack_40 = (undefined1 *)0x141a068a5;
  cVar6 = FUN_141a664c0(param_1);
  if ((bVar8 & cVar6 == '\0') == 0) {
    return;
  }
  puStack_40 = (undefined1 *)0x141a068b6;
  uVar15 = FUN_1414e04a0(param_1);
  puStack_40 = (undefined1 *)0x141a068be;
  cVar6 = FUN_1414ee2e0(uVar15);
  if ((*(char *)((longlong)param_1 + 0x349) == '\0') && (*(char *)(lVar14 + 0x4d) == '\0')) {
    puStack_40 = (undefined1 *)0x141a068dc;
    cVar10 = FUN_143165f30(param_1[0x59]);
    if (cVar10 != '\0') goto LAB_141a068e4;
    bVar5 = true;
  }
  else {
LAB_141a068e4:
    bVar5 = false;
  }
  if ((*(char *)((longlong)param_1 + 0x349) == '\x01') && (*(char *)(lVar14 + 0x4d) == '\x01')) {
    bVar4 = true;
  }
  else {
    bVar4 = false;
  }
  if (bVar4 || (cVar6 != '\0' || bVar5)) {
    return;
  }
  *(undefined1 *)((longlong)param_1 + 0x349) = *(undefined1 *)(lVar14 + 0x4d);
  if (*(char *)(lVar14 + 0x4d) != '\0') {
    puStack_40 = (undefined1 *)0x141a0691d;
    uVar15 = FUN_1414e04a0(param_1);
    puStack_40 = (undefined1 *)0x141a06925;
    cVar6 = FUN_1414ee2e0(uVar15);
    if (cVar6 == '\0') {
      uVar15 = 1;
      goto LAB_141a0692f;
    }
  }
  uVar15 = 0;
LAB_141a0692f:
  if ((*(char *)(lVar14 + 0x4d) == '\0') && (param_3 != 0)) {
    puStack_40 = (undefined1 *)0x141a0694d;
    FUN_141a3b0b0(param_1,uVar15,1);
    plVar3 = (longlong *)param_1[0x60];
    if (plVar3 != (longlong *)0x0) {
      iVar2 = *(int *)((longlong)plVar3 + 0xc);
      if (iVar2 < _DAT_1461958d4) {
        uVar18 = iVar2 >> 0x1f & 0xffff;
        uVar12 = iVar2 + uVar18;
        lVar14 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar12 >> 0x10) * 8) +
                 (longlong)(int)((uVar12 & 0xffff) - uVar18) * 0x18;
      }
      else {
        lVar14 = 0;
      }
      if ((*(uint *)(lVar14 + 8) >> 0x1d & 1) == 0) {
        puStack_40 = &LAB_141a069a9;
        (**(code **)(*plVar3 + 0x280))(plVar3,4);
      }
    }
    auStackX_20[0] = 9;
    puStack_40 = (undefined1 *)0x141a069be;
    FUN_141a34370(param_1,auStackX_20,1);
  }
  else {
    puStack_40 = (undefined1 *)0x141a069ce;
    FUN_141a3b0b0(param_1,uVar15,0);
  }
  return;
}


