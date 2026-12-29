// Entry: 141a19a20
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a19a20(longlong *param_1)

{
  longlong *plVar1;
  int *piVar2;
  char cVar3;
  int iVar4;
  uint uVar5;
  int iVar6;
  undefined8 uVar7;
  longlong lVar8;
  longlong lVar9;
  longlong lVar10;
  longlong lVar11;
  undefined **ppuVar12;
  longlong *plVar13;
  undefined8 uVar14;
  uint uVar15;
  int *piVar16;
  short *psVar17;
  int iVar18;
  int iVar19;
  undefined1 auStack_2d8 [32];
  undefined1 uStack_2b8;
  longlong lStack_2a8;
  undefined8 uStack_2a0;
  longlong *plStack_298;
  longlong lStack_290;
  int iStack_288;
  undefined4 uStack_284;
  undefined1 *puStack_280;
  undefined8 uStack_278;
  undefined8 uStack_270;
  undefined8 uStack_268;
  longlong lStack_260;
  int iStack_258;
  longlong lStack_250;
  longlong *plStack_248;
  undefined4 uStack_240;
  longlong lStack_238;
  longlong *plStack_230;
  undefined4 uStack_228;
  longlong lStack_220;
  longlong *plStack_218;
  undefined4 uStack_210;
  longlong lStack_208;
  longlong *plStack_200;
  undefined4 uStack_1f8;
  longlong lStack_1f0;
  longlong *plStack_1e8;
  undefined4 uStack_1e0;
  longlong lStack_1d8;
  longlong *plStack_1d0;
  undefined4 uStack_1c8;
  longlong lStack_1c0;
  longlong *plStack_1b8;
  undefined4 uStack_1b0;
  longlong lStack_1a8;
  longlong *plStack_1a0;
  undefined4 uStack_198;
  undefined1 auStack_190 [8];
  longlong lStack_188;
  longlong lStack_170;
  char cStack_15c;
  undefined1 auStack_158 [32];
  undefined *puStack_138;
  undefined8 uStack_130;
  longlong *plStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined8 uStack_108;
  undefined8 uStack_100;
  undefined *puStack_f8;
  undefined8 uStack_f0;
  undefined **ppuStack_e8;
  undefined8 uStack_e0;
  undefined *puStack_d8;
  undefined8 uStack_d0;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined *puStack_b8;
  undefined8 uStack_b0;
  undefined **ppuStack_a8;
  undefined8 uStack_a0;
  undefined *puStack_98;
  longlong *plStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined *puStack_78;
  undefined8 uStack_70;
  longlong *plStack_68;
  undefined8 uStack_60;
  undefined *puStack_58;
  longlong *plStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  ulonglong uStack_38;
  
  uStack_38 = _DAT_146061e68 ^ (ulonglong)auStack_2d8;
  uVar7 = (**(code **)(*param_1 + 0x160))();
  lVar8 = func_0x00014183ec60(uVar7);
  if (lVar8 != 0) {
    *(undefined1 *)(lVar8 + 0x823) = 0;
  }
  lVar9 = FUN_1414e04a0(param_1);
  switch(*(undefined1 *)(lVar9 + 0x178)) {
  case 1:
  case 7:
  case 9:
  case 10:
    if ((lVar8 != 0) && (cVar3 = func_0x000141843d60(lVar8), cVar3 != '\0')) {
      FUN_141915840(auStack_190,lVar8 + 0xb50);
      if (cStack_15c == '\x03') {
        FUN_14184cf70(lVar8,1);
      }
      if (lStack_170 != 0) {
        FUN_141ca4720();
      }
      if (lStack_188 != 0) {
        FUN_141ca4720();
      }
    }
    lVar8 = func_0x0001414e1470(param_1);
    if (((lVar8 != 0) && (*(longlong *)(lVar8 + 0x28) != -1)) &&
       (cVar3 = FUN_1414ee360(lVar8), cVar3 == '\0')) {
      lVar9 = FUN_1414e0a30(lVar8);
      if ((lVar9 != 0) && (*(char *)((longlong)param_1 + 0x349) == '\0')) {
        FUN_1414fbd20(lVar8,*(char *)(lVar9 + 0x4d) == '\0');
      }
      goto LAB_141a1a71f;
    }
    break;
  case 2:
    lVar8 = func_0x0001414e1470(param_1);
    if (*(longlong *)(lVar8 + 0x28) != -1) {
      lStack_2a8 = 0;
      uStack_2a0 = 0;
      FUN_140813ba0(&lStack_2a8,0x23);
      iVar6 = (int)uStack_2a0 + 0x23;
      uStack_2a0 = CONCAT44(uStack_2a0._4_4_,iVar6);
      if (uStack_2a0._4_4_ < iVar6) {
        FUN_1408136b0(&lStack_2a8);
        iVar6 = (int)uStack_2a0;
      }
      lVar8 = lStack_2a8;
      FUN_141c6cfd0(lStack_2a8,&UNK_144bea050,0x46);
      plStack_298 = &lStack_290;
      lStack_290 = 0;
      iStack_288 = iVar6;
      if (iVar6 == 0) {
        uStack_284 = 0;
      }
      else {
        FUN_1408132f0(&lStack_290,iVar6,0);
        func_0x0001443f7454(lStack_290,lVar8,(longlong)iVar6 * 2);
      }
      FUN_141a5c230(&lStack_220,&lStack_290);
      plStack_298 = &lStack_238;
      lStack_238 = lStack_220;
      plStack_230 = plStack_218;
      if (plStack_218 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_218 + 1) = (int)plStack_218[1] + 1;
        UNLOCK();
        lVar8 = lStack_2a8;
      }
      uStack_228 = uStack_210;
      uStack_278 = 0;
      FUN_14157d880(param_1,&lStack_238,0,0);
      if (plStack_218 != (longlong *)0x0) {
        LOCK();
        plVar13 = plStack_218 + 1;
        lVar8 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*plStack_218)(plStack_218);
          LOCK();
          piVar16 = (int *)((longlong)plStack_218 + 0xc);
          iVar6 = *piVar16;
          *piVar16 = *piVar16 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_218 + 8))(plStack_218,1);
          }
        }
        lVar8 = lStack_2a8;
      }
      if (lVar8 != 0) {
        FUN_141ca4720(lVar8);
      }
      goto LAB_141a1a71f;
    }
    cVar3 = FUN_141a664c0(param_1);
    if ((cVar3 == '\0') && (cVar3 = FUN_141a658a0(param_1), cVar3 == '\0')) break;
    plStack_298 = &lStack_2a8;
    lStack_2a8 = 0;
    uStack_2a0 = 0;
    FUN_140813ba0(&lStack_2a8,0x22);
    iVar6 = (int)uStack_2a0 + 0x22;
    uStack_2a0 = CONCAT44(uStack_2a0._4_4_,iVar6);
    if (uStack_2a0._4_4_ < iVar6) {
      FUN_1408136b0(&lStack_2a8);
    }
    FUN_141c6cfd0(lStack_2a8,&UNK_144bea0a0,0x44);
    FUN_141a5c230(&lStack_1f0,&lStack_2a8);
    plStack_298 = &lStack_208;
    lStack_208 = lStack_1f0;
    plStack_200 = plStack_1e8;
    if (plStack_1e8 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_1e8 + 1) = (int)plStack_1e8[1] + 1;
      UNLOCK();
    }
    uStack_1f8 = uStack_1e0;
    uStack_270 = 0;
    FUN_14157d880(param_1,&lStack_208,0,0);
    plVar13 = plStack_1e8;
    goto code_r0x000141a1a6e9;
  case 4:
  case 6:
    lVar10 = func_0x0001414e1470(param_1);
    if (*(longlong *)(lVar10 + 0x28) != -1) {
      psVar17 = (short *)&UNK_144bea140;
      if (*(char *)(lVar9 + 0x178) == '\x04') {
        psVar17 = (short *)&UNK_144bea0f0;
      }
      lStack_2a8 = 0;
      iVar6 = 0;
      uStack_2a0 = 0;
      if (*psVar17 != 0) {
        lVar8 = -1;
        do {
          lVar8 = lVar8 + 1;
        } while (psVar17[lVar8] != 0);
        iVar18 = (int)lVar8 + 1;
        iVar4 = 0;
        iVar19 = iVar6;
        if (0 < iVar18) {
          FUN_140813ba0(&lStack_2a8,iVar18);
          iVar4 = uStack_2a0._4_4_;
          iVar19 = (int)uStack_2a0;
        }
        iVar6 = iVar19 + iVar18;
        uStack_2a0 = CONCAT44(uStack_2a0._4_4_,iVar6);
        if (iVar4 < iVar6) {
          FUN_1408136b0(&lStack_2a8,iVar19);
          iVar6 = (int)uStack_2a0;
        }
        FUN_141c6cfd0(lStack_2a8,psVar17,(longlong)iVar18 * 2);
      }
      plStack_298 = &lStack_290;
      lStack_290 = 0;
      iStack_288 = iVar6;
      if (iVar6 == 0) {
        uStack_284 = 0;
      }
      else {
        FUN_1408132f0(&lStack_290,iVar6,0);
        func_0x0001443f7454(lStack_290,lStack_2a8,(longlong)iVar6 * 2);
      }
      FUN_141a5c230(&lStack_1c0,&lStack_290);
      lStack_1d8 = lStack_1c0;
      plStack_1d0 = plStack_1b8;
      if (plStack_1b8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_1b8 + 1) = (int)plStack_1b8[1] + 1;
        UNLOCK();
      }
      uStack_1c8 = uStack_1b0;
      uStack_268 = 0;
      plStack_298 = &lStack_1d8;
      FUN_14157d880(param_1,&lStack_1d8,0,0);
      if (plStack_1b8 != (longlong *)0x0) {
        LOCK();
        plVar13 = plStack_1b8 + 1;
        lVar8 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*plStack_1b8)(plStack_1b8);
          LOCK();
          piVar16 = (int *)((longlong)plStack_1b8 + 0xc);
          iVar6 = *piVar16;
          *piVar16 = *piVar16 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plStack_1b8 + 8))(plStack_1b8,1);
          }
        }
      }
      if (lStack_2a8 != 0) {
        FUN_141ca4720();
      }
      goto LAB_141a1a71f;
    }
    lVar10 = FUN_14361e4a0(param_1,0);
    if (lVar10 != 0) {
      lVar11 = FUN_141adcbd0();
      if ((*(int *)(lVar11 + 0x38) <= *(int *)(*(longlong *)(lVar10 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar11 + 0x38) * 8) == lVar11 + 0x30)) {
        uVar7 = func_0x000141445560(param_1);
        FUN_14143c790(uVar7);
        uVar7 = FUN_1414df2a0(param_1);
        FUN_1414fa990(uVar7,*(undefined1 *)(lVar9 + 0x178));
        if (*(char *)(lVar9 + 0x178) == '\x04') {
          if (lVar8 != 0) {
            iVar6 = *(int *)(lVar8 + 0xc);
            if (iVar6 < _DAT_1461958d4) {
              uVar15 = iVar6 >> 0x1f & 0xffff;
              uVar5 = iVar6 + uVar15;
              lVar9 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                      (longlong)(int)((uVar5 & 0xffff) - uVar15) * 0x18;
            }
            else {
              lVar9 = 0;
            }
            if ((*(uint *)(lVar9 + 8) >> 0x1d & 1) == 0) {
              *(undefined1 *)(lVar8 + 0x823) = 99;
            }
          }
          plStack_298 = &lStack_2a8;
          lStack_2a8 = 0;
          uStack_2a0 = 0;
          FUN_140813ba0(&lStack_2a8,0xb);
          iVar6 = (int)uStack_2a0 + 0xb;
          uStack_2a0 = CONCAT44(uStack_2a0._4_4_,iVar6);
          if (uStack_2a0._4_4_ < iVar6) {
            FUN_1408136b0(&lStack_2a8);
          }
          FUN_141c6cfd0(lStack_2a8,&UNK_144bd1c80,0x16);
          uStack_2b8 = 0;
          FUN_14175bfb0(lVar10,&lStack_2a8,0,4);
        }
        else if (lVar8 != 0) {
          iVar6 = *(int *)(lVar8 + 0xc);
          piVar16 = (int *)0x0;
          if (iVar6 < _DAT_1461958d4) {
            uVar15 = iVar6 >> 0x1f & 0xffff;
            uVar5 = iVar6 + uVar15;
            lVar9 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                    (longlong)(int)((uVar5 & 0xffff) - uVar15) * 0x18;
          }
          else {
            lVar9 = 0;
          }
          if (((*(uint *)(lVar9 + 8) >> 0x1d & 1) == 0) && (*(char *)(lVar8 + 0x823) != 'd')) {
            cVar3 = func_0x000141843d60(lVar8);
            if (cVar3 != '\0') {
              FUN_141915840(auStack_190,lVar8 + 0xb50);
              if (cStack_15c == '\x02') {
                FUN_14184cf70(lVar8,1);
              }
              FUN_141854a60(lVar8);
              if (lStack_170 != 0) {
                FUN_141ca4720();
              }
              if (lStack_188 != 0) {
                FUN_141ca4720();
              }
            }
            *(undefined1 *)(lVar8 + 0x823) = 100;
            uVar7 = (**(code **)(*param_1 + 0x160))(param_1);
            FUN_141856a20(lVar8,uVar7);
            iVar6 = *(int *)(lVar8 + 0x934);
            if ((iVar6 != -1) && (*(int *)(lVar8 + 0x218) != *(int *)(lVar8 + 0x244))) {
              lVar9 = lVar8 + 0x248;
              if (*(longlong *)(lVar8 + 0x250) != 0) {
                lVar9 = *(longlong *)(lVar8 + 0x250);
              }
              iVar4 = *(int *)(lVar9 + ((longlong)*(int *)(lVar8 + 600) - 1U & (longlong)iVar6) * 4)
              ;
              if (iVar4 != -1) {
                lVar8 = *(longlong *)(lVar8 + 0x210);
                iVar19 = iVar4;
                do {
                  if (*(int *)(lVar8 + (longlong)iVar19 * 0x14) == iVar6) goto code_r0x000141a1a1f0;
                  iVar19 = *(int *)(lVar8 + 0xc + (longlong)iVar19 * 0x14);
                } while (iVar19 != -1);
              }
            }
            plStack_298 = &lStack_2a8;
            lStack_2a8 = 0;
            uStack_2a0 = 0;
            FUN_140813ba0(&lStack_2a8,0xd);
            iVar6 = (int)uStack_2a0 + 0xd;
            uStack_2a0 = CONCAT44(uStack_2a0._4_4_,iVar6);
            if (uStack_2a0._4_4_ < iVar6) {
              FUN_1408136b0(&lStack_2a8);
            }
            FUN_141c6cfd0(lStack_2a8,&UNK_144b7e768,0x1a);
            uStack_2b8 = 1;
            FUN_14175bfb0(lVar10,&lStack_2a8,0,6);
          }
        }
        goto LAB_141a1a71f;
      }
    }
    break;
  case 5:
    lVar8 = FUN_1414e1050(param_1);
    FUN_1408076f0(lVar8 + 0x2e8);
    goto LAB_141a1a71f;
  }
  FUN_141c89bc0(&lStack_250);
  uVar7 = func_0x0001414e1470(param_1);
  cVar3 = FUN_1414d42e0(uVar7,&lStack_250);
  if (cVar3 == '\0') {
    plStack_298 = &lStack_1a8;
    lStack_1a8 = lStack_250;
    plStack_1a0 = plStack_248;
    if (plStack_248 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_248 + 1) = (int)plStack_248[1] + 1;
      UNLOCK();
    }
    uStack_198 = uStack_240;
    puStack_280 = (undefined1 *)0x0;
    FUN_14157d880(param_1,&lStack_1a8,0,0);
    lVar8 = param_1[0x58];
    ppuVar12 = (undefined **)(lVar8 + 0x2a0);
    if (*ppuVar12 == (undefined *)0x0) {
      ppuStack_e8 = (undefined **)0x0;
      uStack_d0 = param_1;
      puStack_d8 = &UNK_144bebf88;
      puStack_f8 = &UNK_141a05090;
      if (ppuVar12 != &puStack_f8) {
        puStack_b8 = *ppuVar12;
        uStack_b0 = *(undefined8 *)(lVar8 + 0x2a8);
        ppuStack_a8 = *(undefined ***)(lVar8 + 0x2b0);
        uStack_a0 = *(undefined8 *)(lVar8 + 0x2b8);
        puStack_98 = *(undefined **)(lVar8 + 0x2c0);
        plStack_90 = *(longlong **)(lVar8 + 0x2c8);
        uStack_88 = *(undefined8 *)(lVar8 + 0x2d0);
        uStack_80 = *(undefined8 *)(lVar8 + 0x2d8);
        *ppuVar12 = &UNK_141a05090;
        *(undefined8 *)(lVar8 + 0x2a8) = uStack_f0;
        *(undefined8 *)(lVar8 + 0x2b0) = 0;
        *(undefined8 *)(lVar8 + 0x2b8) = uStack_e0;
        uStack_d0._0_4_ = SUB84(param_1,0);
        uStack_d0._4_4_ = (undefined4)((ulonglong)param_1 >> 0x20);
        *(undefined4 *)(lVar8 + 0x2c0) = 0x44bebf88;
        *(undefined4 *)(lVar8 + 0x2c4) = 1;
        *(undefined4 *)(lVar8 + 0x2c8) = (undefined4)uStack_d0;
        *(undefined4 *)(lVar8 + 0x2cc) = uStack_d0._4_4_;
        *(undefined8 *)(lVar8 + 0x2d0) = uStack_c8;
        *(undefined8 *)(lVar8 + 0x2d8) = uStack_c0;
        puStack_f8 = puStack_b8;
        uStack_f0 = uStack_b0;
        ppuStack_e8 = ppuStack_a8;
        uStack_e0 = uStack_a0;
        puStack_d8 = puStack_98;
        uStack_d0 = plStack_90;
        uStack_c8 = uStack_88;
        uStack_c0 = uStack_80;
      }
      if (puStack_f8 != (undefined *)0x0) {
        ppuVar12 = &puStack_d8;
        if (ppuStack_e8 != (undefined **)0x0) {
          ppuVar12 = ppuStack_e8;
        }
        (**(code **)(*ppuVar12 + 0x10))();
      }
    }
  }
  else {
    FUN_141a33870(param_1);
    FUN_141a28da0(param_1);
    lVar8 = func_0x00014153d070(param_1);
    if ((lVar8 == 0) || (*(char *)(lVar8 + 0x95) == '\0')) {
      if (*(char *)(lVar9 + 0x178) == '\x02') {
        plVar13 = (longlong *)FUN_14361e4a0(param_1,0);
        if (plVar13 != (longlong *)0x0) {
          lVar8 = FUN_141adcbd0();
          if ((*(int *)(lVar8 + 0x38) <= *(int *)(plVar13[2] + 0x38)) &&
             (*(longlong *)(*(longlong *)(plVar13[2] + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8)
              == lVar8 + 0x30)) {
            FUN_1414e3d50(lVar9,&lStack_260,2);
            lVar8 = lStack_260;
            plStack_298 = &lStack_290;
            lStack_290 = 0;
            iStack_288 = iStack_258;
            if (iStack_258 == 0) {
              uStack_284 = 0;
            }
            else {
              FUN_1408132f0(&lStack_290,iStack_258,0);
              func_0x0001443f7454(lStack_290,lVar8,(longlong)iStack_258 * 2);
            }
            lVar8 = FUN_1414e0510(*(undefined8 *)(lVar9 + 0xb0),&lStack_290,2);
            if (lVar8 == 0) {
              uVar7 = func_0x00014153d070(param_1);
              func_0x00014153ed00(uVar7);
              plStack_128 = (longlong *)0x0;
              uStack_118 = &UNK_144bebf88;
              puStack_138 = &UNK_141a05840;
              puStack_280 = auStack_158;
              plStack_298 = &lStack_2a8;
              lStack_2a8 = 0;
              uStack_2a0 = 0;
              uStack_110 = plVar13;
              FUN_140813ba0(&lStack_2a8,0x27);
              iVar6 = (int)uStack_2a0 + 0x27;
              uStack_2a0 = CONCAT44(uStack_2a0._4_4_,iVar6);
              if (uStack_2a0._4_4_ < iVar6) {
                FUN_1408136b0(&lStack_2a8);
              }
              FUN_141c6cfd0(lStack_2a8,&UNK_144bea190,0x4e);
              uVar7 = FUN_141a5c230(auStack_158,&lStack_2a8);
              plStack_298 = (longlong *)0x0;
              uVar14 = (**(code **)(*param_1 + 0x160))(param_1);
              lVar8 = FUN_14157d880(uVar14,uVar7,0,0);
              ppuVar12 = (undefined **)(lVar8 + 0x350);
              if (ppuVar12 != &puStack_138) {
                puStack_78 = *ppuVar12;
                uStack_70 = *(undefined8 *)(lVar8 + 0x358);
                plStack_68 = *(longlong **)(lVar8 + 0x360);
                uStack_60 = *(undefined8 *)(lVar8 + 0x368);
                puStack_58 = *(undefined **)(lVar8 + 0x370);
                plStack_50 = *(longlong **)(lVar8 + 0x378);
                uStack_48 = *(undefined8 *)(lVar8 + 0x380);
                uStack_40 = *(undefined8 *)(lVar8 + 0x388);
                *ppuVar12 = puStack_138;
                *(undefined8 *)(lVar8 + 0x358) = uStack_130;
                *(longlong **)(lVar8 + 0x360) = plStack_128;
                *(undefined8 *)(lVar8 + 0x368) = uStack_120;
                *(undefined4 *)(lVar8 + 0x370) = (undefined4)uStack_118;
                *(undefined4 *)(lVar8 + 0x374) = uStack_118._4_4_;
                *(undefined4 *)(lVar8 + 0x378) = (undefined4)uStack_110;
                *(undefined4 *)(lVar8 + 0x37c) = uStack_110._4_4_;
                *(undefined8 *)(lVar8 + 0x380) = uStack_108;
                *(undefined8 *)(lVar8 + 0x388) = uStack_100;
                uStack_118 = puStack_58;
                uStack_110 = plStack_50;
                uStack_108 = uStack_48;
                uStack_100 = uStack_40;
                puStack_138 = puStack_78;
                uStack_130 = uStack_70;
                plStack_128 = plStack_68;
                uStack_120 = uStack_60;
              }
              if (puStack_138 != (undefined *)0x0) {
                plVar13 = &uStack_118;
                if (plStack_128 != (longlong *)0x0) {
                  plVar13 = plStack_128;
                }
                (**(code **)(*plVar13 + 0x10))();
              }
            }
            else {
              uVar7 = func_0x000141445560();
              FUN_14143c790(uVar7);
              lVar9 = FUN_1414454e0(param_1);
              *(undefined1 *)(lVar9 + 0x129) = 1;
              uVar7 = FUN_1414a1d80(param_1);
              FUN_1414bf530(uVar7,2);
              uVar7 = FUN_141cc0d30(lVar8);
              uVar7 = FUN_140805450(&lStack_2a8,uVar7);
              uStack_2b8 = 0;
              FUN_14175bfb0(plVar13,uVar7,0,2);
            }
            if (lStack_260 != 0) {
              FUN_141ca4720();
            }
          }
        }
      }
      else {
        FUN_141a14680(param_1);
      }
    }
    else {
      plStack_128 = (longlong *)0x0;
      uStack_118 = &UNK_144bebf88;
      puStack_138 = &UNK_141a05470;
      uStack_110 = param_1;
      FUN_14153d880(lVar8,&puStack_138);
    }
    FUN_141a6ee80(param_1);
    uVar7 = func_0x0001414e1470(param_1);
    FUN_1414f8ff0(uVar7);
  }
  plVar13 = plStack_248;
code_r0x000141a1a6e9:
  if (plVar13 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar13 + 1;
    lVar8 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar13)(plVar13);
      LOCK();
      piVar16 = (int *)((longlong)plVar13 + 0xc);
      iVar6 = *piVar16;
      *piVar16 = *piVar16 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar13 + 8))(plVar13,1);
      }
    }
  }
LAB_141a1a71f:
  FUN_1443f1b00(uStack_38 ^ (ulonglong)auStack_2d8);
  return;
  while (iVar4 = piVar2[3], iVar4 != -1) {
code_r0x000141a1a1f0:
    piVar2 = (int *)(lVar8 + (longlong)iVar4 * 0x14);
    if (*piVar2 == iVar6) {
      piVar16 = piVar2;
      break;
    }
  }
  plStack_298 = *(longlong **)(piVar16 + 1);
  uVar7 = FUN_141d8d130(&plStack_298,&lStack_260);
  uStack_2b8 = (undefined1)iVar6;
  FUN_14175bfb0(lVar10,uVar7,0,6);
  goto LAB_141a1a71f;
}


