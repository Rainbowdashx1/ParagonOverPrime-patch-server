// Requested: 143a032b1
// Entry: 143a02a10
// End: 143a0392b
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143a02a10(longlong *param_1,char *param_2,longlong param_3,longlong **param_4)

{
  int *piVar1;
  char *pcVar2;
  undefined4 *puVar3;
  undefined4 *puVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  char cVar8;
  longlong lVar9;
  longlong lVar10;
  undefined8 uVar11;
  undefined8 *puVar12;
  undefined8 *puVar13;
  longlong *plVar14;
  undefined8 uVar15;
  int iVar16;
  undefined4 *puVar17;
  undefined *puVar18;
  short *psVar19;
  int iVar20;
  int iVar21;
  longlong *plVar22;
  longlong *plVar23;
  bool bVar24;
  undefined1 auStack_388 [32];
  longlong **pplStack_368;
  longlong *plStack_358;
  int iStack_350;
  int iStack_34c;
  longlong *plStack_348;
  undefined4 uStack_340;
  longlong *plStack_338;
  undefined8 uStack_330;
  undefined *puStack_328;
  undefined8 uStack_320;
  undefined4 *puStack_318;
  undefined4 uStack_310;
  longlong alStack_308 [2];
  undefined8 uStack_2f8;
  longlong *plStack_2f0;
  undefined4 uStack_2e8;
  undefined8 uStack_2e0;
  longlong *plStack_2d8;
  undefined4 uStack_2d0;
  undefined8 uStack_2c8;
  longlong lStack_2c0;
  undefined8 uStack_2b8;
  longlong lStack_2b0;
  longlong alStack_2a8 [2];
  undefined1 auStack_298 [8];
  longlong *plStack_290;
  undefined1 auStack_280 [8];
  longlong *plStack_278;
  undefined1 auStack_268 [8];
  longlong *plStack_260;
  undefined1 auStack_250 [8];
  longlong *plStack_248;
  undefined1 auStack_238 [8];
  longlong *plStack_230;
  undefined1 auStack_220 [8];
  longlong *plStack_218;
  undefined1 auStack_208 [8];
  longlong *plStack_200;
  undefined1 auStack_1e8 [112];
  undefined1 auStack_178 [16];
  undefined1 auStack_168 [16];
  undefined1 auStack_158 [24];
  undefined1 auStack_140 [24];
  undefined1 auStack_128 [8];
  undefined8 uStack_120;
  undefined4 uStack_b8;
  undefined4 uStack_b0;
  undefined4 uStack_ac;
  longlong lStack_a8;
  longlong *plStack_a0;
  undefined4 uStack_98;
  char cStack_90;
  undefined4 uStack_88;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  longlong lStack_78;
  longlong *plStack_70;
  undefined4 uStack_68;
  char cStack_60;
  ulonglong uStack_58;
  
  uStack_58 = _DAT_146061e68 ^ (ulonglong)auStack_388;
  plVar14 = (longlong *)0x0;
  plStack_348 = param_1;
  if (*param_4 != (longlong *)&DAT_1444f7a80) {
    iVar21 = 0;
    *(undefined4 *)(param_4 + 1) = 0;
    iVar20 = 0;
    if (*(int *)((longlong)param_4 + 0xc) != 0) {
      FUN_140813ba0(param_4);
      iVar21 = *(int *)(param_4 + 1);
      iVar20 = *(int *)((longlong)param_4 + 0xc);
    }
    *(int *)(param_4 + 1) = iVar21;
    if (iVar20 < iVar21) {
      FUN_1408136b0(param_4);
    }
  }
  pcVar2 = param_2 + 0xb8;
  if (*(undefined **)pcVar2 != &DAT_1444f7a80) {
    iVar21 = 0;
    param_2[0xc0] = '\0';
    param_2[0xc1] = '\0';
    param_2[0xc2] = '\0';
    param_2[0xc3] = '\0';
    iVar20 = 0;
    if (*(int *)(param_2 + 0xc4) != 0) {
      FUN_140813ba0(pcVar2);
      iVar21 = *(int *)(param_2 + 0xc0);
      iVar20 = *(int *)(param_2 + 0xc4);
    }
    *(int *)(param_2 + 0xc0) = iVar21;
    if (iVar20 < iVar21) {
      FUN_1408136b0(pcVar2);
    }
  }
  if (*(int *)(param_3 + 0x30) == 0) {
    puVar18 = &DAT_1444f7a80;
  }
  else {
    puVar18 = *(undefined **)(param_3 + 0x28);
  }
  lVar9 = func_0x0001443f746c(puVar18,&UNK_145459790);
  if (*(int *)(param_3 + 0x30) == 0) {
    puVar18 = &DAT_1444f7a80;
  }
  else {
    puVar18 = *(undefined **)(param_3 + 0x28);
  }
  lVar10 = -1;
  do {
    lVar10 = lVar10 + 1;
  } while (*(short *)(puVar18 + lVar10 * 2) != 0);
  if (lVar9 - (longlong)puVar18 >> 1 == (longlong)((int)lVar10 + -7)) {
    puStack_328 = (undefined *)0x0;
    iStack_350 = 0;
    iStack_34c = 0;
    uStack_320 = 0;
    plStack_358 = (longlong *)0x0;
    if (*(int *)(param_3 + 0x30) == 0) {
      psVar19 = (short *)&DAT_1444f7a80;
LAB_143a02b4b:
      if (*psVar19 != 0) {
        lVar9 = -1;
        do {
          lVar9 = lVar9 + 1;
        } while (psVar19[lVar9] != 0);
        iVar20 = (int)lVar9 + 1;
        iVar21 = 0;
        if (0 < iVar20) {
          FUN_140813ba0(&plStack_358,iVar20);
          iVar21 = iStack_350;
        }
        iStack_350 = iVar20 + iVar21;
        if (iStack_34c < iStack_350) {
          FUN_1408136b0(&plStack_358);
        }
        FUN_141c6cfd0(plStack_358,psVar19,(longlong)iVar20 * 2);
      }
    }
    else {
      psVar19 = *(short **)(param_3 + 0x28);
      if (psVar19 != (short *)0x0) goto LAB_143a02b4b;
    }
    pplStack_368 = &plStack_358;
    cVar8 = FUN_141d221e0(_DAT_146107918,&UNK_1454597a0,&UNK_144605770,&puStack_328);
    if (plStack_358 != (longlong *)0x0) {
      FUN_141ca4720();
    }
    if (cVar8 == '\0') {
      plVar14 = (longlong *)FUN_141ca4cc0(auStack_158,param_3 + 0x28);
      uVar11 = FUN_141ca3870(auStack_280,&UNK_1454597c8,&UNK_1444f7b18,&UNK_1454597b0);
      puVar12 = (undefined8 *)FUN_141cc5630(auStack_178,uVar11);
      lStack_a8 = *plVar14;
      plStack_a0 = (longlong *)plVar14[1];
      uStack_b8 = 4;
      if (plStack_a0 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
        UNLOCK();
      }
      uStack_98 = (undefined4)plVar14[2];
      cStack_90 = '\x01';
      plStack_348 = (longlong *)0x0;
      uStack_340 = 1;
      FUN_1408131c0(&plStack_348,1);
      *(undefined4 *)plStack_348 = uStack_b8;
      plStack_348[1] = CONCAT44(uStack_ac,uStack_b0);
      plStack_348[1] = CONCAT44(uStack_ac,uStack_b0);
      *(undefined4 *)(plStack_348 + 1) = uStack_b0;
      plStack_348[1] = CONCAT44(uStack_ac,uStack_b0);
      *(undefined1 *)(plStack_348 + 5) = 0;
      if (cStack_90 != '\0') {
        plStack_348[2] = lStack_a8;
        plStack_348[3] = (longlong)plStack_a0;
        if (plStack_a0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
          UNLOCK();
        }
        *(undefined4 *)(plStack_348 + 4) = uStack_98;
        *(undefined1 *)(plStack_348 + 5) = 1;
      }
      uStack_2c8 = *puVar12;
      lStack_2c0 = puVar12[1];
      if (lStack_2c0 != 0) {
        LOCK();
        *(int *)(lStack_2c0 + 8) = *(int *)(lStack_2c0 + 8) + 1;
        UNLOCK();
      }
      puVar13 = (undefined8 *)FUN_141ca38d0(auStack_298,&uStack_2c8,&plStack_348);
      uStack_2f8 = *puVar13;
      plStack_2f0 = (longlong *)puVar13[1];
      if (plStack_2f0 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_2f0 + 1) = (int)plStack_2f0[1] + 1;
        UNLOCK();
      }
      uStack_2e8 = *(undefined4 *)(puVar13 + 2);
      if (plStack_290 != (longlong *)0x0) {
        LOCK();
        plVar23 = plStack_290 + 1;
        lVar9 = *plVar23;
        *(int *)plVar23 = (int)*plVar23 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_290)(plStack_290);
          LOCK();
          piVar1 = (int *)((longlong)plStack_290 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plStack_290 + 8))(plStack_290,1);
          }
        }
      }
      FUN_1408056c0(&plStack_348);
      plVar23 = plStack_a0;
      if ((cStack_90 != '\0') && (cStack_90 = '\0', plStack_a0 != (longlong *)0x0)) {
        LOCK();
        plVar22 = plStack_a0 + 1;
        lVar9 = *plVar22;
        *(int *)plVar22 = (int)*plVar22 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_a0)(plStack_a0);
          LOCK();
          piVar1 = (int *)((longlong)plVar23 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plVar23 + 8))(plVar23,1);
          }
        }
      }
      plVar23 = (longlong *)puVar12[1];
      if (plVar23 != (longlong *)0x0) {
        LOCK();
        plVar22 = plVar23 + 1;
        lVar9 = *plVar22;
        *(int *)plVar22 = (int)*plVar22 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar23)(plVar23);
          LOCK();
          piVar1 = (int *)((longlong)plVar23 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plVar23 + 8))(plVar23,1);
          }
        }
      }
      plVar14 = (longlong *)plVar14[1];
      if (plVar14 != (longlong *)0x0) {
        LOCK();
        plVar23 = plVar14 + 1;
        lVar9 = *plVar23;
        *(int *)plVar23 = (int)*plVar23 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar14)(plVar14);
          LOCK();
          piVar1 = (int *)((longlong)plVar14 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plVar14 + 8))(plVar14,1);
          }
        }
      }
      uVar11 = FUN_141cc0d30(&uStack_2f8);
      FUN_140b8a880(param_4,uVar11);
      plVar14 = plStack_2f0;
      if (plStack_2f0 != (longlong *)0x0) {
        LOCK();
        plVar23 = plStack_2f0 + 1;
        lVar9 = *plVar23;
        *(int *)plVar23 = (int)*plVar23 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_2f0)(plStack_2f0);
          LOCK();
          piVar1 = (int *)((longlong)plVar14 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plVar14 + 8))(plVar14,1);
          }
        }
      }
      if (plStack_278 != (longlong *)0x0) {
        LOCK();
        plVar14 = plStack_278 + 1;
        lVar9 = *plVar14;
        *(int *)plVar14 = (int)*plVar14 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_278)(plStack_278);
          LOCK();
          piVar1 = (int *)((longlong)plStack_278 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plStack_278 + 8))(plStack_278,1);
          }
        }
      }
      if (puStack_328 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      FUN_140e7ca00(param_3);
      goto LAB_143a03909;
    }
    puVar18 = &DAT_1444f7a80;
    if ((int)uStack_320 != 0) {
      puVar18 = puStack_328;
    }
    uVar11 = FUN_143a26af0(auStack_1e8,0,puVar18,0);
    FUN_143a009f0(param_3,uVar11);
    FUN_140e7ca00(auStack_1e8);
    if (puStack_328 != (undefined *)0x0) {
      FUN_141ca4720();
    }
    param_1 = plStack_348;
  }
  if (*(int *)(param_3 + 0x24) == 0) {
    uVar11 = FUN_143a50b10(param_3,alStack_2a8,0);
    plStack_348 = (longlong *)FUN_141ca4b90(auStack_140,uVar11);
    uVar11 = FUN_141ca3870(auStack_250,&UNK_145459808,&UNK_1444f7b18,&UNK_1454597f0);
    puVar12 = (undefined8 *)FUN_141cc5630(auStack_168,uVar11);
    uStack_88 = 4;
    lStack_78 = *plStack_348;
    plStack_70 = (longlong *)plStack_348[1];
    if (plStack_70 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
      UNLOCK();
    }
    uStack_68 = (undefined4)plStack_348[2];
    cStack_60 = '\x01';
    puStack_318 = (undefined4 *)0x0;
    uStack_310 = 1;
    FUN_1408131c0(&puStack_318,1);
    *puStack_318 = uStack_88;
    *(ulonglong *)(puStack_318 + 2) = CONCAT44(uStack_7c,uStack_80);
    *(ulonglong *)(puStack_318 + 2) = CONCAT44(uStack_7c,uStack_80);
    puStack_318[2] = uStack_80;
    *(ulonglong *)(puStack_318 + 2) = CONCAT44(uStack_7c,uStack_80);
    *(undefined1 *)(puStack_318 + 10) = 0;
    if (cStack_60 != '\0') {
      *(longlong *)(puStack_318 + 4) = lStack_78;
      *(longlong **)(puStack_318 + 6) = plStack_70;
      if (plStack_70 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
        UNLOCK();
      }
      puStack_318[8] = uStack_68;
      *(undefined1 *)(puStack_318 + 10) = 1;
    }
    uStack_2b8 = *puVar12;
    lStack_2b0 = puVar12[1];
    if (lStack_2b0 != 0) {
      LOCK();
      *(int *)(lStack_2b0 + 8) = *(int *)(lStack_2b0 + 8) + 1;
      UNLOCK();
    }
    puVar13 = (undefined8 *)FUN_141ca38d0(auStack_268,&uStack_2b8,&puStack_318);
    uStack_2e0 = *puVar13;
    plStack_2d8 = (longlong *)puVar13[1];
    if (plStack_2d8 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_2d8 + 1) = (int)plStack_2d8[1] + 1;
      UNLOCK();
    }
    uStack_2d0 = *(undefined4 *)(puVar13 + 2);
    if (plStack_260 != (longlong *)0x0) {
      LOCK();
      plVar14 = plStack_260 + 1;
      lVar9 = *plVar14;
      *(int *)plVar14 = (int)*plVar14 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plStack_260)(plStack_260);
        LOCK();
        piVar1 = (int *)((longlong)plStack_260 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plStack_260 + 8))(plStack_260,1);
        }
      }
    }
    FUN_1408056c0(&puStack_318);
    plVar14 = plStack_70;
    if ((cStack_60 != '\0') && (cStack_60 = '\0', plStack_70 != (longlong *)0x0)) {
      LOCK();
      plVar23 = plStack_70 + 1;
      lVar9 = *plVar23;
      *(int *)plVar23 = (int)*plVar23 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plStack_70)(plStack_70);
        LOCK();
        piVar1 = (int *)((longlong)plVar14 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar14 + 8))(plVar14,1);
        }
      }
    }
    plVar14 = (longlong *)puVar12[1];
    if (plVar14 != (longlong *)0x0) {
      LOCK();
      plVar23 = plVar14 + 1;
      lVar9 = *plVar23;
      *(int *)plVar23 = (int)*plVar23 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plVar14)(plVar14);
        LOCK();
        piVar1 = (int *)((longlong)plVar14 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar14 + 8))(plVar14,1);
        }
      }
    }
    plVar14 = (longlong *)plStack_348[1];
    if (plVar14 != (longlong *)0x0) {
      LOCK();
      plVar23 = plVar14 + 1;
      lVar9 = *plVar23;
      *(int *)plVar23 = (int)*plVar23 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plVar14)(plVar14);
        LOCK();
        piVar1 = (int *)((longlong)plVar14 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar14 + 8))(plVar14,1);
        }
      }
    }
    uVar11 = FUN_141cc0d30(&uStack_2e0);
    FUN_140b8a880(param_4,uVar11);
    plVar14 = plStack_2d8;
    if (plStack_2d8 != (longlong *)0x0) {
      LOCK();
      plVar23 = plStack_2d8 + 1;
      lVar9 = *plVar23;
      *(int *)plVar23 = (int)*plVar23 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plStack_2d8)(plStack_2d8);
        LOCK();
        piVar1 = (int *)((longlong)plVar14 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plVar14 + 8))(plVar14,1);
        }
      }
    }
    if (plStack_248 != (longlong *)0x0) {
      LOCK();
      plVar14 = plStack_248 + 1;
      lVar9 = *plVar14;
      *(int *)plVar14 = (int)*plVar14 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plStack_248)(plStack_248);
        LOCK();
        piVar1 = (int *)((longlong)plStack_248 + 0xc);
        iVar21 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar21 == 1) {
          (**(code **)(*plStack_248 + 8))(plStack_248,1);
        }
      }
    }
    if (alStack_2a8[0] != 0) {
      FUN_141ca4720();
    }
    uVar11 = 2;
LAB_143a02f3f:
    FUN_143a02940(param_1,*(undefined8 *)(param_2 + 0x280),uVar11,param_4);
LAB_143a02f51:
    FUN_140e7ca00(param_3);
    goto LAB_143a03909;
  }
  cVar8 = FUN_143a3f330(param_3,&UNK_144ad2610);
  if (cVar8 == '\0') {
    cVar8 = FUN_143a3f330(param_3,&UNK_145459830);
    if (cVar8 != '\0') goto LAB_143a03554;
    cVar8 = FUN_143a3f330(param_3,&UNK_145459840);
    if (cVar8 != '\0') {
      FUN_143a00ba0(param_3,param_2 + 0xd0);
    }
    if ((DAT_1462acecc != '\0') && (cVar8 = FUN_143a3f330(param_3,&UNK_145459850), cVar8 != '\0')) {
      uVar11 = FUN_141ca3870(auStack_238,&UNK_145417180,&UNK_1444f7b18,&UNK_145417158);
      uVar11 = FUN_141cc0d30(uVar11);
      FUN_140b8a880(param_4,uVar11);
      if (plStack_230 != (longlong *)0x0) {
        LOCK();
        plVar14 = plStack_230 + 1;
        lVar9 = *plVar14;
        *(int *)plVar14 = (int)*plVar14 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_230)(plStack_230);
          LOCK();
          piVar1 = (int *)((longlong)plStack_230 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plStack_230 + 8))(plStack_230,1);
          }
        }
      }
      uVar11 = 7;
      goto LAB_143a02f3f;
    }
    cVar8 = FUN_143a424e0(param_3);
    if (cVar8 != '\0') {
      lVar9 = *param_1;
      uVar11 = FUN_143a00230(auStack_1e8,param_3);
      pplStack_368 = param_4;
      (**(code **)(lVar9 + 0x460))(param_1,param_2,uVar11,0);
      FUN_140e7ca00(param_3);
      goto LAB_143a03909;
    }
    cVar8 = FUN_143a42090(param_3);
    if ((cVar8 == '\0') || (DAT_146111964 == '\0')) {
      cVar8 = FUN_143a42090(param_3);
      if (cVar8 != '\0') {
        uVar11 = FUN_141ca3870(auStack_208,&UNK_145459910,&UNK_1444f7b18,&UNK_1454598f0);
        uVar11 = FUN_141cc0d30(uVar11);
        FUN_140b8a880(param_4,uVar11);
        if (plStack_200 != (longlong *)0x0) {
          LOCK();
          plVar14 = plStack_200 + 1;
          lVar9 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plStack_200)(plStack_200);
            LOCK();
            piVar1 = (int *)((longlong)plStack_200 + 0xc);
            iVar21 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar21 == 1) {
              (**(code **)(*plStack_200 + 8))(plStack_200,1);
              FUN_140e7ca00(param_3);
              goto LAB_143a03909;
            }
          }
        }
      }
      goto LAB_143a02f51;
    }
    if (*(longlong *)(param_2 + 0x1a0) != 0) {
      (**(code **)(*param_1 + 0x490))(param_1,param_2);
    }
    if ((*(longlong *)(param_2 + 0x280) != 0) &&
       (cVar8 = (**(code **)(*param_1 + 0x4e0))(param_1), cVar8 != '\0')) {
      FUN_143a1e430(param_1,*(undefined8 *)(param_2 + 0x280));
    }
    uVar11 = func_0x000141f22cf0();
    uVar11 = FUN_1439ff2d0(uVar11);
    *(undefined8 *)(param_2 + 0x1a0) = uVar11;
    FUN_14381f900(uVar11,param_3);
    FUN_14381e5c0(*(undefined8 *)(param_2 + 0x1a0));
    lVar9 = *(longlong *)(param_2 + 0x1a0);
    if (lVar9 == 0) {
      uVar11 = FUN_141ca3870(auStack_220,&UNK_1454598a0,&UNK_1444f7b18,&UNK_145459860);
      uVar11 = FUN_141cc0d30(uVar11);
      FUN_140b8a880(param_4,uVar11);
      if (plStack_218 != (longlong *)0x0) {
        LOCK();
        plVar14 = plStack_218 + 1;
        lVar9 = *plVar14;
        *(int *)plVar14 = (int)*plVar14 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_218)(plStack_218);
          LOCK();
          piVar1 = (int *)((longlong)plStack_218 + 0xc);
          iVar21 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar21 == 1) {
            (**(code **)(*plStack_218 + 8))(plStack_218,1);
          }
        }
      }
      uVar11 = 8;
      goto LAB_143a02f3f;
    }
    if (*(longlong *)(lVar9 + 0x30) == 0) {
      FUN_143a02940(param_1,*(undefined8 *)(param_2 + 0x280),8,lVar9 + 0xb0);
      param_2[0x1a0] = '\0';
      param_2[0x1a1] = '\0';
      param_2[0x1a2] = '\0';
      param_2[0x1a3] = '\0';
      param_2[0x1a4] = '\0';
      param_2[0x1a5] = '\0';
      param_2[0x1a6] = '\0';
      param_2[0x1a7] = '\0';
      FUN_140e7ca00(param_3);
      goto LAB_143a03909;
    }
  }
  else {
LAB_143a03554:
    if (*(longlong *)(param_2 + 0x1a0) != 0) {
      (**(code **)(*param_1 + 0x490))(param_1,param_2);
    }
    if (*(longlong *)(param_2 + 0x280) != 0) {
      FUN_141f13170(*(undefined8 *)(*(longlong *)(param_2 + 0x280) + 0x20));
    }
    if (*param_2 != '\x06') {
      plStack_358 = (longlong *)FUN_142755060();
      plStack_348 = (longlong *)plStack_358[0x23];
      if (plStack_348 == (longlong *)0x0) {
        (**(code **)(*plStack_358 + 0x3a0))(plStack_358);
        plStack_348 = (longlong *)plStack_358[0x23];
      }
      plVar23 = plStack_348;
      puVar12 = (undefined8 *)FUN_142754580(alStack_308);
      iVar21 = (int)plVar23[6];
      iVar20 = *(int *)(puVar12 + 1);
      if (iVar20 < 2) {
        plStack_358 = (longlong *)0x0;
        plStack_348 = (longlong *)plStack_348[5];
        bVar24 = iVar21 == 0;
        iStack_350 = iVar21;
        if (!bVar24) {
          FUN_1408132f0(&plStack_358,iVar21,0);
          plVar14 = plStack_358;
          func_0x0001443f7454(plStack_358,plStack_348,(longlong)iVar21 * 2);
          iVar21 = iStack_350;
          goto LAB_143a037f3;
        }
      }
      else {
        plStack_338 = (longlong *)*puVar12;
        iVar16 = iVar21 + -1;
        *puVar12 = 0;
        if (iVar21 == 0) {
          iVar16 = 0;
        }
        puVar12[1] = 0;
        plStack_358 = (longlong *)CONCAT44(plStack_358._4_4_,iVar16);
        uStack_330 = CONCAT44(*(int *)((longlong)puVar12 + 0xc),iVar20);
        if (*(int *)((longlong)puVar12 + 0xc) < iVar20 + iVar16) {
          FUN_140813ba0(&plStack_338,iVar20 + iVar16);
          iVar16 = (int)plStack_358;
        }
        FUN_141c42e00(&plStack_338,plStack_348[5],iVar16);
        plVar14 = plStack_338;
        iVar21 = (int)uStack_330;
        plStack_338 = (longlong *)0x0;
        uStack_330 = 0;
LAB_143a037f3:
        bVar24 = iVar21 == 0;
      }
      plVar23 = (longlong *)&DAT_1444f7a80;
      if (!bVar24) {
        plVar23 = plVar14;
      }
      FUN_143a26af0(auStack_1e8,param_3,plVar23,1);
      if (plVar14 != (longlong *)0x0) {
        FUN_141ca4720(plVar14);
      }
      if (alStack_308[0] != 0) {
        FUN_141ca4720();
      }
      lVar9 = *param_1;
      uVar11 = FUN_143a00230(auStack_128,auStack_1e8);
      pplStack_368 = param_4;
      cVar8 = (**(code **)(lVar9 + 0x460))(param_1,param_2,uVar11,0);
      if (cVar8 == '\0') {
        lVar9 = *param_1;
        uVar11 = FUN_143a50b10(auStack_1e8,alStack_308,0);
        (**(code **)(lVar9 + 0x4e8))(param_1,param_2,uVar11,param_4);
        if (alStack_308[0] != 0) {
          FUN_141ca4720();
        }
        FUN_140e7ca00(auStack_1e8);
        FUN_140e7ca00(param_3);
      }
      else {
        FUN_141e27ad0(0,1);
        FUN_143a4af40(param_2 + 0xd0,&UNK_144ad2610,0,0x146131de8);
        FUN_143a4af40(param_2 + 0xd0,&UNK_145459830,0,0x146131de8);
        FUN_140e7ca00(auStack_1e8);
        FUN_140e7ca00(param_3);
      }
      goto LAB_143a03909;
    }
    iVar21 = *(int *)(param_2 + 0x228);
    puVar4 = *(undefined4 **)(param_2 + 0x220);
    plStack_338 = (longlong *)0x0;
    uStack_330 = CONCAT44(uStack_330._4_4_,iVar21);
    iVar20 = 0;
    if (iVar21 != 0) {
      FUN_140813260(&plStack_338,iVar21,0);
      puVar17 = puVar4;
      do {
        uVar5 = puVar17[1];
        uVar6 = puVar17[2];
        uVar7 = puVar17[3];
        puVar3 = (undefined4 *)((longlong)puVar17 + ((longlong)plStack_338 - (longlong)puVar4));
        *puVar3 = *puVar17;
        puVar3[1] = uVar5;
        puVar3[2] = uVar6;
        puVar3[3] = uVar7;
        iVar21 = iVar21 + -1;
        puVar17 = puVar17 + 4;
      } while (iVar21 != 0);
      iVar20 = (int)uStack_330;
    }
    plVar23 = plStack_338;
    plVar22 = plStack_338 + (longlong)iVar20 * 2;
    for (plVar14 = plStack_338; plVar14 != plVar22; plVar14 = plVar14 + 2) {
      if (*plVar14 != 0) {
        FUN_143a08dd0(param_2,*(undefined8 *)(*plVar14 + 400));
      }
    }
    FUN_141e27ad0(0,1);
    if (plVar23 != (longlong *)0x0) {
      FUN_141ca4720(plVar23);
    }
    uVar11 = func_0x000141f22cf0();
    FUN_141f66ea0(uVar11,&UNK_1444f7b60);
    uVar15 = FUN_143b9c3b0();
    FUN_141f63d70(auStack_128,uVar15);
    uStack_120 = uVar11;
    uVar11 = FUN_141f7c930(auStack_128);
    *(undefined8 *)(param_2 + 0x1a0) = uVar11;
    FUN_14381f900(uVar11,param_2 + 0xd0);
    FUN_14381e5c0(*(undefined8 *)(param_2 + 0x1a0));
    if (*(longlong *)(*(longlong *)(param_2 + 0x1a0) + 0x30) == 0) {
      FUN_143a02940(param_1,*(undefined8 *)(param_2 + 0x280),8,*(longlong *)(param_2 + 0x1a0) + 0xb0
                   );
      param_2[0x1a0] = '\0';
      param_2[0x1a1] = '\0';
      param_2[0x1a2] = '\0';
      param_2[0x1a3] = '\0';
      param_2[0x1a4] = '\0';
      param_2[0x1a5] = '\0';
      param_2[0x1a6] = '\0';
      param_2[0x1a7] = '\0';
      FUN_140e7ca00(param_3);
      goto LAB_143a03909;
    }
  }
  FUN_140e7ca00(param_3);
LAB_143a03909:
  FUN_1443f1b00(uStack_58 ^ (ulonglong)auStack_388);
  return;
}

