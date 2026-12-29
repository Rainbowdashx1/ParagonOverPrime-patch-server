// Requested: 1419ad6b0
// Entry: 1419ad6b0
// End: 1419ae1ed
// Status: ok

void FUN_1419ad6b0(longlong param_1,char param_2,undefined1 param_3,int param_4,int param_5)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  ulonglong uVar4;
  uint uVar5;
  int iVar6;
  int iVar7;
  longlong lVar8;
  int **ppiVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  undefined *puVar12;
  int iVar13;
  int *piVar14;
  undefined1 auStackX_8 [8];
  char cStackX_10;
  undefined1 uStackX_18;
  char cStackX_20;
  uint uVar15;
  undefined **ppuVar16;
  int *piStack_3d8;
  undefined8 uStack_3d0;
  undefined8 uStack_3c8;
  longlong *plStack_3c0;
  undefined4 uStack_3b8;
  longlong lStack_3b0;
  undefined8 uStack_3a8;
  undefined **ppuStack_3a0;
  longlong lStack_398;
  longlong lStack_390;
  undefined8 uStack_388;
  int iStack_380;
  undefined8 uStack_378;
  int iStack_370;
  undefined4 uStack_36c;
  undefined *puStack_368;
  undefined8 uStack_360;
  undefined *puStack_358;
  undefined8 uStack_350;
  undefined8 *puStack_348;
  undefined8 uStack_340;
  longlong *plStack_338;
  undefined4 uStack_330;
  undefined *puStack_328;
  int iStack_320;
  longlong lStack_318;
  ulonglong uStack_310;
  undefined8 uStack_308;
  longlong *plStack_300;
  undefined4 uStack_2f8;
  undefined8 uStack_2f0;
  longlong *plStack_2e8;
  undefined4 uStack_2e0;
  undefined8 uStack_2d8;
  longlong *plStack_2d0;
  undefined4 uStack_2c8;
  undefined8 uStack_2c0;
  longlong lStack_2b8;
  undefined4 uStack_2b0;
  undefined1 auStack_2a8 [8];
  undefined1 auStack_2a0 [8];
  undefined *apuStack_298 [2];
  undefined8 *puStack_288;
  undefined *apuStack_258 [2];
  undefined8 uStack_248;
  undefined *puStack_238;
  longlong lStack_230;
  undefined *apuStack_218 [2];
  undefined8 uStack_208;
  undefined *puStack_1f8;
  longlong lStack_1f0;
  undefined *apuStack_1d8 [2];
  undefined8 uStack_1c8;
  undefined *puStack_1b8;
  longlong lStack_1b0;
  undefined *apuStack_198 [2];
  undefined8 uStack_188;
  undefined *puStack_178;
  longlong lStack_170;
  undefined *apuStack_158 [2];
  undefined8 uStack_148;
  undefined *puStack_138;
  longlong lStack_130;
  undefined1 auStack_118 [24];
  undefined1 auStack_100 [8];
  longlong *plStack_f8;
  undefined1 auStack_e8 [8];
  longlong *plStack_e0;
  undefined1 auStack_d0 [24];
  undefined1 auStack_b8 [24];
  undefined1 auStack_a0 [24];
  undefined1 auStack_88 [24];
  undefined1 auStack_70 [48];
  
  uVar15 = 0;
  uStackX_18 = param_3;
  FUN_1419abfe0();
  piStack_3d8 = (int *)0x0;
  uStack_3d0 = 0;
  if (param_2 == '\0') {
    lVar8 = func_0x000141445db0(param_1);
    ppiVar9 = (int **)(lVar8 + 0x1c8);
  }
  else {
    if (param_2 != '\x01') goto LAB_1419ad75d;
    lVar8 = func_0x000141445db0(param_1);
    ppiVar9 = (int **)(lVar8 + 0x1d8);
  }
  if (&piStack_3d8 != ppiVar9) {
    iVar13 = *(int *)(ppiVar9 + 1);
    uStack_3d0 = CONCAT44(uStack_3d0._4_4_,iVar13);
    piVar14 = *ppiVar9;
    if (iVar13 == 0) {
      uStack_3d0 = 0;
    }
    else {
      FUN_140863120(&piStack_3d8,iVar13,0);
      func_0x0001443f7454(piStack_3d8,piVar14,(longlong)iVar13 << 2);
    }
  }
LAB_1419ad75d:
  uVar4 = uStack_3d0;
  lVar8 = (longlong)(int)uStack_3d0;
  iVar13 = (int)uStack_3d0 + 1;
  uStack_3d0 = CONCAT44(uStack_3d0._4_4_,iVar13);
  if (uStack_3d0._4_4_ < iVar13) {
    FUN_140813370(&piStack_3d8,uVar4 & 0xffffffff);
    iVar13 = (int)uStack_3d0;
  }
  piStack_3d8[lVar8] = param_4;
  FUN_140819de0(piStack_3d8,iVar13,uStackX_18,auStackX_8);
  cStackX_10 = '\0';
  uVar10 = func_0x000141445db0(param_1);
  cStackX_20 = FUN_14144bff0(uVar10);
  if (cStackX_20 != '\0') {
    if (param_4 < 0x3e9) {
      if (iVar13 < 1) {
        iVar7 = 0;
      }
      else {
        uVar5 = rand();
        iVar6 = (int)((float)(uVar5 & 0x7fff) * (float)iVar13 * 3.051851e-05);
        iVar7 = iVar13 + -1;
        if (iVar6 <= iVar13 + -1) {
          iVar7 = iVar6;
        }
      }
      param_4 = piStack_3d8[iVar7];
      cStackX_10 = '\x01';
    }
    if (param_5 == 0) {
      uVar5 = rand();
      iVar7 = (int)((float)(uVar5 & 0x7fff) * 0.00015259255);
      param_5 = 4;
      if (iVar7 < 5) {
        param_5 = iVar7;
      }
      param_5 = param_5 + 1;
      if (param_5 == 3) {
        param_5 = 4;
      }
      cStackX_10 = '\x01';
    }
  }
  FUN_141444f30(&lStack_318,param_4 * 1000 + 1);
  lVar8 = lStack_318;
  puVar11 = &uStack_378;
  puStack_348 = &uStack_378;
  uStack_378 = 0;
  iVar7 = (int)uStack_310;
  iStack_370 = iVar7;
  if (iVar7 == 0) {
    uStack_36c = 0;
  }
  else {
    FUN_1408132f0(&uStack_378,uStack_310 & 0xffffffff,0);
    func_0x0001443f7454(uStack_378,lVar8,(longlong)iVar7 * 2);
  }
  uVar10 = FUN_1414a7550(param_1);
  uVar10 = FUN_1414a2c20(uVar10,&uStack_378);
  lVar8 = **(longlong **)(param_1 + 0x2f8);
  (**(code **)(lVar8 + 0x2e0))(*(longlong **)(param_1 + 0x2f8),uVar10,0,lVar8,uVar15,puVar11);
  FUN_141444f30(&puStack_328,param_4);
  puVar11 = (undefined8 *)(param_1 + 0x268);
  if ((undefined *)*puVar11 != &DAT_144be3e50) {
    *(undefined4 *)(param_1 + 0x270) = 0;
    iVar7 = *(int *)(param_1 + 0x274);
    iVar6 = 0;
    if (iVar7 != 6) {
      FUN_140813ba0(puVar11,6);
      iVar6 = *(int *)(param_1 + 0x270);
      iVar7 = *(int *)(param_1 + 0x274);
    }
    *(int *)(param_1 + 0x270) = iVar6 + 6;
    if (iVar7 < iVar6 + 6) {
      FUN_1408136b0(puVar11);
    }
    puVar11 = (undefined8 *)*puVar11;
    *puVar11 = 0x490074006f0042;
    *(undefined4 *)(puVar11 + 1) = 0x44;
  }
  *(char *)(param_1 + 0x278) = param_2;
  *(undefined1 *)(param_1 + 0x279) = uStackX_18;
  lStack_3b0 = 0;
  uStack_3a8 = 0;
  FUN_140813ba0(&lStack_3b0,3);
  iVar7 = (int)uStack_3a8 + 3;
  uStack_3a8 = CONCAT44(uStack_3a8._4_4_,iVar7);
  if (uStack_3a8._4_4_ < iVar7) {
    FUN_1408136b0(&lStack_3b0);
  }
  FUN_141c6cfd0(lStack_3b0,&UNK_144be3e5c,6);
  uVar10 = FUN_141ca4b90(auStack_118,&lStack_3b0);
  (**(code **)(**(longlong **)(param_1 + 0x2a0) + 0x2d8))(*(longlong **)(param_1 + 0x2a0),uVar10);
  if (lStack_3b0 != 0) {
    FUN_141ca4720();
  }
  puVar12 = &DAT_1444f7a80;
  if (iStack_320 != 0) {
    puVar12 = puStack_328;
  }
  puVar11 = (undefined8 *)FUN_141d7e0a0(&puStack_348,puVar12,1);
  FUN_141a581c0(&uStack_340,param_1,*puVar11);
  uStack_2f0 = uStack_340;
  plStack_2e8 = plStack_338;
  if (plStack_338 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_338 + 1) = (int)plStack_338[1] + 1;
    UNLOCK();
    iVar13 = (int)uStack_3d0;
  }
  uStack_2e0 = uStack_330;
  (**(code **)(**(longlong **)(param_1 + 0x2a8) + 0x2d8))();
  lVar8 = *(longlong *)(param_1 + 0x2c8);
  puVar11 = (undefined8 *)(lVar8 + 0x260);
  if ((undefined *)*puVar11 != &DAT_144be3e68) {
    *(undefined4 *)(lVar8 + 0x268) = 0;
    iVar7 = *(int *)(lVar8 + 0x26c);
    iVar6 = 0;
    if (iVar7 != 0xb) {
      FUN_140813ba0(puVar11,0xb);
      iVar6 = *(int *)(lVar8 + 0x268);
      iVar7 = *(int *)(lVar8 + 0x26c);
    }
    *(int *)(lVar8 + 0x268) = iVar6 + 0xb;
    if (iVar7 < iVar6 + 0xb) {
      FUN_1408136b0(puVar11);
    }
    puVar11 = (undefined8 *)*puVar11;
    *puVar11 = 0x4c0074006f0042;
    puVar11[1] = 0x6e00690067006f;
    *(undefined4 *)(puVar11 + 2) = 0x440049;
    *(undefined2 *)((longlong)puVar11 + 0x14) = 0;
    lVar8 = *(longlong *)(param_1 + 0x2c8);
  }
  puVar11 = (undefined8 *)(lVar8 + 0x270);
  if ((undefined *)*puVar11 != &DAT_144be3e80) {
    *(undefined4 *)(lVar8 + 0x278) = 0;
    iVar7 = *(int *)(lVar8 + 0x27c);
    iVar6 = 0;
    if (iVar7 != 0xc) {
      FUN_140813ba0(puVar11,0xc);
      iVar6 = *(int *)(lVar8 + 0x278);
      iVar7 = *(int *)(lVar8 + 0x27c);
    }
    *(int *)(lVar8 + 0x278) = iVar6 + 0xc;
    if (iVar7 < iVar6 + 0xc) {
      FUN_1408136b0(puVar11);
    }
    puVar11 = (undefined8 *)*puVar11;
    *puVar11 = 0x550074006f0042;
    puVar11[1] = 0x4e007200650073;
    puVar11[2] = 0x6b00630069;
  }
  uStack_2d8 = uStack_340;
  plStack_2d0 = plStack_338;
  if (plStack_338 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_338 + 1) = (int)plStack_338[1] + 1;
    UNLOCK();
    iVar13 = (int)uStack_3d0;
  }
  uStack_2c8 = uStack_330;
  plVar3 = *(longlong **)(*(longlong *)(param_1 + 0x2c8) + 0x298);
  (**(code **)(*plVar3 + 0x2d8))(plVar3,&uStack_2d8);
  *(char *)(*(longlong *)(param_1 + 0x2c8) + 0x280) = param_2;
  *(int *)(param_1 + 0x2d0) = param_4;
  FUN_1415919a0(*(undefined8 *)(param_1 + 0x2e8));
  FUN_141c89bc0(&uStack_3c8);
  iVar7 = 0;
  if (0 < iVar13) {
    piVar14 = piStack_3d8;
    do {
      puStack_368 = (undefined *)0x0;
      uStack_360 = 0;
      FUN_141c42ea0(&puStack_368,*piVar14);
      puVar12 = &DAT_1444f7a80;
      if ((int)uStack_360 != 0) {
        puVar12 = puStack_368;
      }
      puVar11 = (undefined8 *)FUN_141d7e0a0(auStack_2a8,puVar12,1);
      puVar11 = (undefined8 *)FUN_141a581c0(auStack_100,param_1,*puVar11);
      plVar3 = plStack_f8;
      uVar10 = *puVar11;
      *puVar11 = uStack_3c8;
      lVar8 = puVar11[1];
      puVar11[1] = plStack_3c0;
      uStack_3b8 = *(undefined4 *)(puVar11 + 2);
      uStack_3c8 = uVar10;
      plStack_3c0 = (longlong *)lVar8;
      if (plStack_f8 != (longlong *)0x0) {
        LOCK();
        plVar1 = plStack_f8 + 1;
        lVar8 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*plStack_f8)(plStack_f8);
          LOCK();
          piVar2 = (int *)((longlong)plVar3 + 0xc);
          iVar13 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar13 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3,1);
          }
        }
        iVar13 = (int)uStack_3d0;
      }
      uVar15 = uVar15 & 0xfffffffb;
      if (puStack_368 != (undefined *)0x0) {
        FUN_141ca4720();
      }
      lStack_390 = 0;
      uStack_388 = CONCAT44(uStack_388._4_4_,iVar13);
      lStack_398 = param_1;
      if (iVar13 == 0) {
        uStack_388 = 0;
      }
      else {
        FUN_140863120(&lStack_390,iVar13,0);
        func_0x0001443f7454(lStack_390,piStack_3d8,(longlong)iVar13 << 2);
      }
      puStack_288 = (undefined8 *)0x0;
      iStack_380 = iVar7;
      puStack_288 = (undefined8 *)FUN_141cb3430(0x28);
      *puStack_288 = &UNK_144b7fb58;
      puStack_288[1] = lStack_398;
      puStack_288[2] = 0;
      puStack_288[2] = lStack_390;
      lStack_390 = 0;
      *(undefined4 *)(puStack_288 + 3) = (undefined4)uStack_388;
      *(undefined4 *)((longlong)puStack_288 + 0x1c) = uStack_388._4_4_;
      uStack_388 = 0;
      *(int *)(puStack_288 + 4) = iStack_380;
      *puStack_288 = &UNK_144be5c48;
      if (puStack_288 + 1 != (longlong *)0x0) {
        apuStack_298[0] = &UNK_14198b130;
      }
      uStack_2c0 = uStack_3c8;
      lStack_2b8 = (longlong)plStack_3c0;
      if (plStack_3c0 != (longlong *)0x0) {
        LOCK();
        *(int *)((longlong)plStack_3c0 + 8) = *(int *)((longlong)plStack_3c0 + 8) + 1;
        UNLOCK();
        iVar13 = (int)uStack_3d0;
      }
      uStack_2b0 = uStack_3b8;
      (**(code **)(**(longlong **)(param_1 + 0x2e8) + 0x4a8))
                (*(longlong **)(param_1 + 0x2e8),&uStack_2c0,apuStack_298);
      if (lStack_390 != 0) {
        FUN_141ca4720();
      }
      if (*piVar14 == *(int *)(param_1 + 0x2d0)) {
        (**(code **)(**(longlong **)(param_1 + 0x2e8) + 0x4b0))
                  (*(longlong **)(param_1 + 0x2e8),iVar7);
      }
      iVar7 = iVar7 + 1;
      piVar14 = piVar14 + 1;
    } while (iVar7 < iVar13);
  }
  puStack_358 = (undefined *)0x0;
  uStack_350 = 0;
  uVar15 = uVar15 | 8;
  FUN_141c42ea0(&puStack_358,*(undefined4 *)(param_1 + 0x2d0));
  puVar12 = &DAT_1444f7a80;
  if ((int)uStack_350 != 0) {
    puVar12 = puStack_358;
  }
  puVar11 = (undefined8 *)FUN_141d7e0a0(auStack_2a0,puVar12,1);
  puVar11 = (undefined8 *)FUN_141a581c0(auStack_e8,param_1,*puVar11);
  uVar10 = *puVar11;
  *puVar11 = uStack_3c8;
  plVar3 = (longlong *)puVar11[1];
  puVar11[1] = plStack_3c0;
  uStack_3b8 = *(undefined4 *)(puVar11 + 2);
  uStack_3c8 = uVar10;
  plStack_3c0 = plVar3;
  if (plStack_e0 != (longlong *)0x0) {
    LOCK();
    plVar3 = plStack_e0 + 1;
    lVar8 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_e0)(plStack_e0);
      LOCK();
      piVar14 = (int *)((longlong)plStack_e0 + 0xc);
      iVar13 = *piVar14;
      *piVar14 = *piVar14 + -1;
      UNLOCK();
      if (iVar13 == 1) {
        (**(code **)(*plStack_e0 + 8))(plStack_e0,1);
      }
    }
  }
  if (puStack_358 != (undefined *)0x0) {
    FUN_141ca4720();
  }
  uStack_308 = uStack_3c8;
  plStack_300 = plStack_3c0;
  if (plStack_3c0 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_3c0 + 1) = (int)plStack_3c0[1] + 1;
    UNLOCK();
  }
  uStack_2f8 = uStack_3b8;
  FUN_1415afe50(*(undefined8 *)(param_1 + 0x2e8),&uStack_308);
  *(char *)(param_1 + 0x2d4) = (char)param_5;
  FUN_1415919a0(*(undefined8 *)(param_1 + 0x2f0));
  ppuVar16 = apuStack_258;
  uStack_248 = 0;
  puStack_238 = &UNK_144501cc0;
  apuStack_258[0] = &UNK_14198ad10;
  lStack_230 = param_1;
  uVar10 = FUN_14198db60(param_1,auStack_d0,1);
  lVar8 = **(longlong **)(param_1 + 0x2f0);
  (**(code **)(lVar8 + 0x4a8))
            (*(longlong **)(param_1 + 0x2f0),uVar10,apuStack_258,lVar8,uVar15,ppuVar16);
  ppuStack_3a0 = apuStack_218;
  uStack_208 = 0;
  puStack_1f8 = &UNK_144501cc0;
  apuStack_218[0] = &UNK_14198af80;
  lStack_1f0 = param_1;
  uVar10 = FUN_14198db60(param_1,auStack_b8,2);
  (**(code **)(**(longlong **)(param_1 + 0x2f0) + 0x4a8))
            (*(longlong **)(param_1 + 0x2f0),uVar10,apuStack_218);
  ppuStack_3a0 = apuStack_1d8;
  uStack_1c8 = 0;
  puStack_1b8 = &UNK_144501cc0;
  apuStack_1d8[0] = &UNK_14198b120;
  lStack_1b0 = param_1;
  uVar10 = FUN_14198db60(param_1,auStack_a0,3);
  (**(code **)(**(longlong **)(param_1 + 0x2f0) + 0x4a8))
            (*(longlong **)(param_1 + 0x2f0),uVar10,apuStack_1d8);
  ppuStack_3a0 = apuStack_198;
  uStack_188 = 0;
  puStack_178 = &UNK_144501cc0;
  apuStack_198[0] = &UNK_14198b110;
  lStack_170 = param_1;
  uVar10 = FUN_14198db60(param_1,auStack_88,4);
  (**(code **)(**(longlong **)(param_1 + 0x2f0) + 0x4a8))
            (*(longlong **)(param_1 + 0x2f0),uVar10,apuStack_198);
  ppuStack_3a0 = apuStack_158;
  uStack_148 = 0;
  puStack_138 = &UNK_144501cc0;
  apuStack_158[0] = &UNK_14198ae80;
  lStack_130 = param_1;
  uVar10 = FUN_14198db60(param_1,auStack_70,5);
  (**(code **)(**(longlong **)(param_1 + 0x2f0) + 0x4a8))
            (*(longlong **)(param_1 + 0x2f0),uVar10,apuStack_158);
  (**(code **)(**(longlong **)(param_1 + 0x2f0) + 0x4b0))
            (*(longlong **)(param_1 + 0x2f0),*(byte *)(param_1 + 0x2d4) - 1);
  FUN_141b1fa90(param_1,cStackX_20);
  if (cStackX_10 != '\0') {
    FUN_14199fbf0(param_1);
  }
  plVar3 = plStack_3c0;
  if (plStack_3c0 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_3c0 + 1;
    lVar8 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_3c0)(plStack_3c0);
      LOCK();
      piVar14 = (int *)((longlong)plVar3 + 0xc);
      iVar13 = *piVar14;
      *piVar14 = *piVar14 + -1;
      UNLOCK();
      if (iVar13 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3,1);
      }
    }
  }
  if (plStack_338 != (longlong *)0x0) {
    LOCK();
    plVar3 = plStack_338 + 1;
    lVar8 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_338)(plStack_338);
      LOCK();
      piVar14 = (int *)((longlong)plStack_338 + 0xc);
      iVar13 = *piVar14;
      *piVar14 = *piVar14 + -1;
      UNLOCK();
      if (iVar13 == 1) {
        (**(code **)(*plStack_338 + 8))(plStack_338,1);
      }
    }
  }
  if (puStack_328 != (undefined *)0x0) {
    FUN_141ca4720();
  }
  if (lStack_318 != 0) {
    FUN_141ca4720();
  }
  if (piStack_3d8 != (int *)0x0) {
    FUN_141ca4720();
  }
  return;
}

