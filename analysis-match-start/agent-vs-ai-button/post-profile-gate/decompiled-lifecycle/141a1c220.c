// Entry: 141a1c220
// Requested addresses: 141a1c220
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a1c220(longlong param_1)

{
  int *piVar1;
  undefined8 *puVar2;
  byte bVar3;
  char cVar4;
  uint uVar5;
  int iVar6;
  undefined **ppuVar7;
  longlong lVar8;
  longlong lVar9;
  undefined4 *puVar10;
  int iVar11;
  uint uVar12;
  longlong *plVar13;
  int iVar14;
  longlong lVar15;
  longlong *plVar16;
  longlong lVar17;
  undefined1 auStack_238 [32];
  code *pcStack_218;
  undefined4 uStack_210;
  undefined4 uStack_20c;
  undefined8 uStack_208;
  undefined8 uStack_200;
  undefined8 uStack_1f8;
  undefined8 uStack_1f0;
  undefined8 *puStack_1e8;
  undefined4 uStack_1e0;
  undefined4 uStack_1dc;
  undefined8 uStack_1d8;
  undefined4 uStack_1d0;
  undefined4 uStack_1cc;
  undefined8 uStack_1c8;
  undefined4 uStack_1c0;
  undefined4 uStack_1bc;
  undefined8 uStack_1b8;
  undefined4 uStack_1b0;
  undefined4 uStack_1ac;
  undefined8 uStack_1a8;
  ulonglong uStack_1a0;
  ulonglong uStack_198;
  ulonglong uStack_190;
  longlong *plStack_188;
  int iStack_180;
  undefined8 uStack_178;
  longlong *plStack_170;
  undefined4 uStack_168;
  undefined8 uStack_160;
  longlong *plStack_158;
  undefined4 uStack_150;
  undefined1 auStack_148 [8];
  undefined1 auStack_140 [8];
  undefined1 auStack_138 [8];
  undefined1 auStack_130 [8];
  undefined1 auStack_128 [16];
  undefined4 uStack_118;
  undefined4 uStack_114;
  undefined4 uStack_110;
  undefined4 uStack_10c;
  undefined4 uStack_108;
  undefined4 uStack_104;
  undefined4 uStack_100;
  undefined4 uStack_fc;
  undefined4 uStack_f8;
  undefined4 uStack_f4;
  undefined4 uStack_f0;
  undefined4 uStack_ec;
  undefined4 uStack_e8;
  undefined4 uStack_e4;
  undefined4 uStack_e0;
  undefined4 uStack_dc;
  undefined1 auStack_d8 [8];
  longlong *plStack_d0;
  undefined *puStack_b8;
  undefined8 uStack_b0;
  undefined **ppuStack_a8;
  undefined8 uStack_a0;
  undefined *puStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined *puStack_78;
  undefined8 uStack_70;
  undefined **ppuStack_68;
  undefined8 uStack_60;
  undefined *puStack_58;
  longlong lStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  ulonglong uStack_38;
  
  uStack_38 = DAT_146061e68 ^ (ulonglong)auStack_238;
  FUN_141594500();
  ppuStack_a8 = (undefined **)0x0;
  uStack_90 = param_1;
  puStack_98 = &UNK_144bebf88;
  puStack_b8 = &UNK_141a05090;
  lVar15 = *(longlong *)(param_1 + 0x2c0);
  ppuVar7 = (undefined **)(lVar15 + 0x2a0);
  if (ppuVar7 != &puStack_b8) {
    puStack_b8 = *ppuVar7;
    uStack_70 = *(undefined8 *)(lVar15 + 0x2a8);
    puStack_78 = puStack_b8;
    ppuStack_a8 = *(undefined ***)(lVar15 + 0x2b0);
    uStack_60 = *(undefined8 *)(lVar15 + 0x2b8);
    ppuStack_68 = ppuStack_a8;
    puStack_58 = *(undefined **)(lVar15 + 0x2c0);
    lStack_50 = *(longlong *)(lVar15 + 0x2c8);
    uStack_48 = *(undefined8 *)(lVar15 + 0x2d0);
    uStack_40 = *(undefined8 *)(lVar15 + 0x2d8);
    *ppuVar7 = &UNK_141a05090;
    *(undefined8 *)(lVar15 + 0x2a8) = uStack_b0;
    *(undefined8 *)(lVar15 + 0x2b0) = 0;
    *(undefined8 *)(lVar15 + 0x2b8) = uStack_a0;
    uStack_90._0_4_ = (undefined4)param_1;
    uStack_90._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
    *(undefined4 *)(lVar15 + 0x2c0) = 0x44bebf88;
    *(undefined4 *)(lVar15 + 0x2c4) = 1;
    *(undefined4 *)(lVar15 + 0x2c8) = (undefined4)uStack_90;
    *(undefined4 *)(lVar15 + 0x2cc) = uStack_90._4_4_;
    *(undefined8 *)(lVar15 + 0x2d0) = uStack_88;
    *(undefined8 *)(lVar15 + 0x2d8) = uStack_80;
    puStack_98 = puStack_58;
    uStack_90 = lStack_50;
    uStack_88 = uStack_48;
    uStack_80 = uStack_40;
    uStack_b0 = uStack_70;
    uStack_a0 = uStack_60;
  }
  if (puStack_b8 != (undefined *)0x0) {
    ppuVar7 = &puStack_98;
    if (ppuStack_a8 != (undefined **)0x0) {
      ppuVar7 = ppuStack_a8;
    }
    (**(code **)(*ppuVar7 + 0x10))();
  }
  FUN_143156f60(*(undefined8 *)(param_1 + 0x2f0),&plStack_188);
  plVar16 = plStack_188 + iStack_180;
  plVar13 = plStack_188;
  if (plStack_188 != plVar16) {
    do {
      lVar15 = *plVar13;
      if (lVar15 != 0) {
        lVar8 = FUN_141ba66d0();
        if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar15 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar15 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
          iVar6 = *(int *)(lVar15 + 0xc);
          if (iVar6 < _DAT_1461958d4) {
            uVar12 = iVar6 >> 0x1f & 0xffff;
            uVar5 = iVar6 + uVar12;
            lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                    (longlong)(int)((uVar5 & 0xffff) - uVar12) * 0x18;
          }
          else {
            lVar8 = 0;
          }
          if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) {
            *(longlong *)(lVar15 + 0x340) = param_1;
            iVar6 = *(int *)(param_1 + 0x2b8);
            *(int *)(param_1 + 0x2b8) = iVar6 + 1;
            if (*(int *)(param_1 + 700) < iVar6 + 1) {
              FUN_1408133f0(param_1 + 0x2b0,iVar6);
            }
            *(longlong *)(*(longlong *)(param_1 + 0x2b0) + (longlong)iVar6 * 8) = lVar15;
          }
        }
      }
      plVar13 = plVar13 + 1;
    } while (plVar13 != plVar16);
  }
  if (plStack_188 != (longlong *)0x0) {
    FUN_141ca4720(plStack_188);
  }
  plVar16 = *(longlong **)(param_1 + 0x2b0);
  iVar6 = *(int *)(param_1 + 0x2b8) / 2;
  lVar15 = 0;
  if (0 < iVar6) {
    plVar13 = plVar16 + (longlong)*(int *)(param_1 + 0x2b8) + -1;
    do {
      lVar8 = plVar16[lVar15];
      plVar16[lVar15] = *plVar13;
      *plVar13 = lVar8;
      lVar15 = lVar15 + 1;
      plVar13 = plVar13 + -1;
    } while (lVar15 < iVar6);
    plVar16 = *(longlong **)(param_1 + 0x2b0);
  }
  *(undefined1 *)(*plVar16 + 0x338) = 1;
  puStack_1e8 = &uStack_208;
  uStack_208 = 0;
  uStack_200 = 0;
  FUN_140813ba0(&uStack_208,0x1b);
  iVar6 = (int)uStack_200 + 0x1b;
  uStack_200 = CONCAT44(uStack_200._4_4_,iVar6);
  if (uStack_200._4_4_ < iVar6) {
    FUN_1408136b0(&uStack_208);
  }
  FUN_141c6cfd0(uStack_208,&UNK_144be9d90,0x36);
  FUN_141a5c230(&uStack_160,&uStack_208);
  puStack_1e8 = &uStack_1f8;
  uStack_1f8 = 0;
  uStack_1f0 = 0;
  FUN_140813ba0(&uStack_1f8,0x22);
  iVar6 = (int)uStack_1f0 + 0x22;
  uStack_1f0 = CONCAT44(uStack_1f0._4_4_,iVar6);
  if (uStack_1f0._4_4_ < iVar6) {
    FUN_1408136b0(&uStack_1f8);
  }
  FUN_141c6cfd0(uStack_1f8,&UNK_144be9dd0,0x44);
  FUN_141a5c230(auStack_d8,&uStack_1f8);
  uStack_178 = uStack_160;
  plStack_170 = plStack_158;
  if (plStack_158 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_158 + 1) = (int)plStack_158[1] + 1;
    UNLOCK();
  }
  uStack_168 = uStack_150;
  FUN_1415afe50(*(undefined8 *)(param_1 + 0x2c0),&uStack_178);
  if (0 < *(int *)(param_1 + 0x2a8)) {
    plVar16 = (longlong *)(param_1 + 0x2a0);
    iVar6 = *(int *)(param_1 + 0x2a8) + -1;
    if (-1 < iVar6) {
      lVar8 = (longlong)iVar6 << 4;
      lVar15 = lVar8;
      do {
        lVar17 = *plVar16 + lVar15;
        lVar9 = func_0x000141f8b2c0(lVar17);
        if (((param_1 == lVar9) ||
            (bVar3 = func_0x000141d81700(*(undefined4 *)(lVar17 + 8),0),
            (*(int *)(lVar17 + 0xc) == 0 & bVar3) != 0)) ||
           (lVar9 = func_0x000141f8b320(lVar17), lVar9 == 0)) {
          iVar11 = *(int *)(param_1 + 0x2a8);
          iVar14 = (iVar11 - iVar6) + -1;
          if (0 < iVar14) {
            iVar14 = 1;
          }
          if (iVar14 != 0) {
            memcpy(lVar8 + *plVar16,(longlong)(iVar11 - iVar14) * 0x10 + *plVar16,
                   (longlong)iVar14 << 4);
            iVar11 = *(int *)(param_1 + 0x2a8);
          }
          *(int *)(param_1 + 0x2a8) = iVar11 + -1;
          FUN_140813730(plVar16);
        }
        lVar8 = lVar8 + -0x10;
        lVar15 = lVar15 + -0x10;
        iVar6 = iVar6 + -1;
      } while (-1 < iVar6);
    }
  }
  lVar8 = func_0x0001443f746c(&UNK_144be9e20,&UNK_14457b294);
  lVar15 = 0;
  while (lVar9 = lVar8, lVar9 != 0) {
    lVar8 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
    lVar15 = lVar9;
  }
  FUN_141d7e0a0(&uStack_1a0,lVar15 + 4,1);
  plVar16 = (longlong *)(param_1 + 0x2a0);
  FUN_141f88ac0(&uStack_1e0,0);
  uStack_1d8 = 0;
  FUN_141f88ac0(&uStack_1e0,param_1);
  uStack_1d8 = uStack_1a0;
  cVar4 = func_0x000141d81700(uStack_1a0 & 0xffffffff,0);
  if ((uStack_1d8._4_4_ != 0 || cVar4 == '\0') &&
     (lVar15 = func_0x000141f8b2c0(&uStack_1e0), lVar15 != 0)) {
    func_0x000141f6db10(lVar15,uStack_1d8);
  }
  FUN_1415283a0(plVar16);
  iVar6 = *(int *)(param_1 + 0x2a8);
  *(int *)(param_1 + 0x2a8) = iVar6 + 1;
  if (*(int *)(param_1 + 0x2ac) < iVar6 + 1) {
    FUN_140813630(plVar16,iVar6);
  }
  puVar10 = (undefined4 *)((longlong)iVar6 * 0x10 + *plVar16);
  *puVar10 = uStack_1e0;
  puVar10[1] = uStack_1dc;
  puVar10[2] = (undefined4)uStack_1d8;
  puVar10[3] = uStack_1d8._4_4_;
  lVar15 = FUN_1414e04a0(param_1);
  if (lVar15 != 0) {
    lVar9 = func_0x0001443f746c(&UNK_144be9e90,&UNK_14457b294);
    lVar8 = 0;
    while (lVar9 != 0) {
      lVar17 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
      lVar8 = lVar9;
      lVar9 = lVar17;
    }
    FUN_141d7e0a0(&uStack_198,lVar8 + 4,1);
    FUN_141f88ac0(&uStack_1d0,0);
    uStack_1c8 = 0;
    FUN_141f88ac0(&uStack_1d0,param_1);
    uStack_1c8 = uStack_198;
    cVar4 = func_0x000141d81700(uStack_198 & 0xffffffff,0);
    if ((uStack_1c8._4_4_ != 0 || cVar4 == '\0') &&
       (lVar8 = func_0x000141f8b2c0(&uStack_1d0), lVar8 != 0)) {
      func_0x000141f6db10(lVar8,uStack_1c8);
    }
    FUN_1415283a0(lVar15 + 0x38);
    iVar6 = *(int *)(lVar15 + 0x40);
    *(int *)(lVar15 + 0x40) = iVar6 + 1;
    if (*(int *)(lVar15 + 0x44) < iVar6 + 1) {
      FUN_140813630(lVar15 + 0x38,iVar6);
    }
    puVar10 = (undefined4 *)((longlong)iVar6 * 0x10 + *(longlong *)(lVar15 + 0x38));
    *puVar10 = uStack_1d0;
    puVar10[1] = uStack_1cc;
    puVar10[2] = (undefined4)uStack_1c8;
    puVar10[3] = uStack_1c8._4_4_;
    lVar9 = func_0x0001443f746c(&UNK_144be9f10,&UNK_14457b294);
    lVar8 = 0;
    while (lVar9 != 0) {
      lVar17 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
      lVar8 = lVar9;
      lVar9 = lVar17;
    }
    FUN_141d7e0a0(&uStack_190,lVar8 + 4,1);
    FUN_141f88ac0(&uStack_1c0,0);
    uStack_1b8 = 0;
    FUN_141f88ac0(&uStack_1c0,param_1);
    uStack_1b8 = uStack_190;
    cVar4 = func_0x000141d81700(uStack_190 & 0xffffffff,0);
    if ((uStack_1b8._4_4_ != 0 || cVar4 == '\0') &&
       (lVar8 = func_0x000141f8b2c0(&uStack_1c0), lVar8 != 0)) {
      func_0x000141f6db10(lVar8,uStack_1b8);
    }
    FUN_1415283a0(lVar15 + 0x48);
    iVar6 = *(int *)(lVar15 + 0x50);
    *(int *)(lVar15 + 0x50) = iVar6 + 1;
    if (*(int *)(lVar15 + 0x54) < iVar6 + 1) {
      FUN_140813630(lVar15 + 0x48,iVar6);
    }
    puVar10 = (undefined4 *)((longlong)iVar6 * 0x10 + *(longlong *)(lVar15 + 0x48));
    *puVar10 = uStack_1c0;
    puVar10[1] = uStack_1bc;
    puVar10[2] = (undefined4)uStack_1b8;
    puVar10[3] = uStack_1b8._4_4_;
  }
  lVar15 = func_0x0001414e1470(param_1);
  if (lVar15 != 0) {
    lVar9 = func_0x0001443f746c(&UNK_144be9f90,&UNK_14457b294);
    lVar8 = 0;
    while (lVar9 != 0) {
      lVar17 = func_0x0001443f746c(lVar9 + 2,&UNK_14457b294);
      lVar8 = lVar9;
      lVar9 = lVar17;
    }
    FUN_141d7e0a0(&puStack_1e8,lVar8 + 4,1);
    puVar2 = puStack_1e8;
    FUN_141f88ac0(&uStack_1b0,0);
    uStack_1a8 = (undefined8 *)0x0;
    FUN_141f88ac0(&uStack_1b0,param_1);
    uStack_1a8 = puVar2;
    cVar4 = func_0x000141d81700((ulonglong)puVar2 & 0xffffffff,0);
    if ((uStack_1a8._4_4_ != 0 || cVar4 == '\0') &&
       (lVar8 = func_0x000141f8b2c0(&uStack_1b0), lVar8 != 0)) {
      func_0x000141f6db10(lVar8,uStack_1a8);
    }
    FUN_1415283a0(lVar15 + 0x78);
    iVar6 = *(int *)(lVar15 + 0x80);
    *(int *)(lVar15 + 0x80) = iVar6 + 1;
    if (*(int *)(lVar15 + 0x84) < iVar6 + 1) {
      FUN_140813630(lVar15 + 0x78,iVar6);
    }
    puVar10 = (undefined4 *)((longlong)iVar6 * 0x10 + *(longlong *)(lVar15 + 0x78));
    *puVar10 = uStack_1b0;
    puVar10[1] = uStack_1ac;
    puVar10[2] = (undefined4)uStack_1a8;
    puVar10[3] = uStack_1a8._4_4_;
  }
  FUN_141a3ee50(param_1);
  pcStack_218 = FUN_141a3b130;
  uStack_210 = 0;
  uStack_118 = 0x41a3b130;
  uStack_114 = 1;
  uStack_110 = 0;
  uStack_10c = uStack_20c;
  lVar15 = FUN_1414e1050(param_1);
  FUN_1419ff030(lVar15 + 0x2a0,auStack_148,param_1,&uStack_118);
  pcStack_218 = (code *)&UNK_141a22d10;
  uStack_210 = 0;
  uStack_108 = 0x41a22d10;
  uStack_104 = 1;
  uStack_100 = 0;
  uStack_fc = uStack_20c;
  lVar15 = FUN_1414e1050(param_1);
  FUN_1419ff030(lVar15 + 0x1c8,auStack_140,param_1,&uStack_108);
  pcStack_218 = (code *)&UNK_141a2fae0;
  uStack_210 = 0;
  uStack_f8 = 0x41a2fae0;
  uStack_f4 = 1;
  uStack_f0 = 0;
  uStack_ec = uStack_20c;
  lVar15 = FUN_1414e1050(param_1);
  FUN_1419fe730(lVar15 + 0x2b8,auStack_138,param_1,&uStack_f8);
  pcStack_218 = FUN_141a3b0b0;
  uStack_210 = 0;
  uStack_e8 = 0x41a3b0b0;
  uStack_e4 = 1;
  uStack_e0 = 0;
  uStack_dc = uStack_20c;
  lVar15 = FUN_1414e1050(param_1);
  FUN_1419ff030(lVar15 + 0x330,auStack_130,param_1,&uStack_e8);
  pcStack_218 = FUN_141a3add0;
  uStack_210 = 0;
  lVar15 = FUN_1414e1050(param_1);
  FUN_1419feeb0(lVar15 + 0x2d0,auStack_128,param_1,&pcStack_218);
  FUN_141a3e830(param_1);
  if (plStack_d0 != (longlong *)0x0) {
    LOCK();
    plVar16 = plStack_d0 + 1;
    lVar15 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar15 == 1) {
      (**(code **)*plStack_d0)(plStack_d0);
      LOCK();
      piVar1 = (int *)((longlong)plStack_d0 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plStack_d0 + 8))(plStack_d0,1);
      }
    }
  }
  if (plStack_158 != (longlong *)0x0) {
    LOCK();
    plVar16 = plStack_158 + 1;
    lVar15 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar15 == 1) {
      (**(code **)*plStack_158)(plStack_158);
      LOCK();
      piVar1 = (int *)((longlong)plStack_158 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plStack_158 + 8))(plStack_158,1);
      }
    }
  }
  FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_238);
  return;
}


