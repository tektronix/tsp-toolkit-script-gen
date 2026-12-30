--==========================================================================
-- Runs the IV Characterization sweep as configured in the IV
-- characterization script generation tool.
--
-- WARNING: Edits made to this file will be lost if changes are made in
--          the IV Characterization Script Generation tool. Be sure to
--          rename this script before making code changes to prevent
--          accidental overwrites.
--==========================================================================
function Sweep()
    local nodes = tsplink.initialize()
    print("Initialized nodes: ", nodes)
    local numberOfSteps    = 10
    local numberOfSweeps   = 10
    local stepToSweepDelay = 0
    local nplc             = 1
    local source_delay     = 0
    local measure_count    = 1
    
    --IMPORTANT: Any remote channel on the same node as a remote bias MUST do a bias done notification
    --           (since the bias and measure signals are on the same tsplink trigger line)
    local ALL_BIAS_MEAS_DONE = 1
    local ALL_STEP_DONE      = 2
    local ALL_SWEEP_DONE     = 3
    
    -- The events used to synchronize the channels
    local sync = {}
    
    -- Combines events into one event using trigger blenders. More than 4 events are chained
    -- through the given blenders (the first stimulus of each additional blender is the output of the previous one).
    local function blend(blenders, events)
        local index, count = 1, 0
        local blender = blenders[index]
        blender.reset()
        blender.orenable = false -- use "AND" mode: requires all stimuli events
        for _, event in ipairs(events) do
            if count == 4 then
                local previous = blender.EVENT_ID
                index = index + 1
                blender = blenders[index]
                blender.stimulus[1] = previous
                count = 1
            end
            count = count + 1
            blender.stimulus[count] = event
        end
        return blender.EVENT_ID
    end
    
    local bias1 = { node_id = 2, slot_id = 3, ch_id = 1 }
    bias1.slot = node[2].slot[bias1.slot_id]
    if bias1.slot.model ~= "MSMU60-2" then error("Expected MSMU60-2 in node[2].slot[" .. bias1.slot_id .. "] but found " .. bias1.slot.model .. ". Please check your configuration.") end
    bias1.ch = bias1.slot.smu[bias1.ch_id]
    bias1.tm = bias1.slot.trigger.model
    bias1.tm_name = bias1.node_id .. bias1.slot_id .. bias1.ch_id .. " Bias Trigger Model"
    bias1.block_id = bias1.node_id .. bias1.slot_id .. bias1.ch_id
    bias1.src_event = bias1.tm.EVENT_NOTIFY1
    bias1.meas_event = bias1.tm.EVENT_NOTIFY2
    
    local step1 = { node_id = 2, slot_id = 1, ch_id = 1 }
    step1.slot = node[2].slot[step1.slot_id]
    if step1.slot.model ~= "MSMU60-2" then error("Expected MSMU60-2 in node[2].slot[" .. step1.slot_id .. "] but found " .. step1.slot.model .. ". Please check your configuration.") end
    step1.ch = step1.slot.smu[step1.ch_id]
    step1.tm = step1.slot.trigger.model
    step1.tm_name = step1.node_id .. step1.slot_id .. step1.ch_id .. " Step Trigger Model"
    step1.block_id = step1.node_id .. step1.slot_id .. step1.ch_id
    step1.src_event = step1.tm.EVENT_NOTIFY1
    step1.meas_event = step1.tm.EVENT_NOTIFY2
    
    local sweep1 = { node_id = 2, slot_id = 1, ch_id = 2 }
    sweep1.slot = node[2].slot[sweep1.slot_id]
    sweep1.ch = sweep1.slot.smu[sweep1.ch_id]
    sweep1.tm = sweep1.slot.trigger.model
    sweep1.tm_name = sweep1.node_id .. sweep1.slot_id .. sweep1.ch_id .. " Sweep Trigger Model"
    sweep1.block_id = sweep1.node_id .. sweep1.slot_id .. sweep1.ch_id
    sweep1.src_event = sweep1.tm.EVENT_NOTIFY3
    sweep1.meas_event = sweep1.tm.EVENT_NOTIFY4
    
    print("Resetting channels...")
    -- Reset the TSP-Link and timer triggers for each node
    for i = 1, 3 do node[2].tsplink.trigger[i].reset() end
    for i = 1, 4 do node[2].trigger.timer[i].reset() end
    bias1.ch.reset()
    step1.ch.reset()
    sweep1.ch.reset()
    
    -- Abort any trigger models that may be running
    -- Only one abort per slot is necessary, so not all channels need to be listed here.
    bias1.tm.abort()
    step1.tm.abort()
    
    print("Configuring channels...")
    -- bias1
    bias1.ch.sense = bias1.ch.SENSE_2WIRE
    bias1.ch.source.func = bias1.slot.smu.FUNC_DC_VOLTAGE
    bias1.ch.source.levelv = 0
    bias1.ch.source.autorangev = bias1.slot.smu.ON
    bias1.ch.source.limiti = 0.1
    bias1.ch.source.delay = source_delay
    bias1.ch.measure.nplc = nplc
    bias1.ch.measure.autorangei = bias1.slot.smu.ON
    bias1.ch.measure.count = measure_count
    bias1.ch.trigger.measure.i(bias1.ch.defbuffer1)
    -- step1
    step1.ch.sense = step1.ch.SENSE_2WIRE
    step1.ch.source.func = step1.slot.smu.FUNC_DC_VOLTAGE
    step1.ch.trigger.source.linearv(0, 1, numberOfSteps)
    step1.ch.source.autorangev = step1.slot.smu.ON
    step1.ch.source.limiti = 0.1
    step1.ch.source.delay = source_delay
    step1.ch.measure.nplc = nplc
    step1.ch.measure.autorangei = step1.slot.smu.ON
    step1.ch.measure.count = measure_count
    step1.ch.trigger.measure.i(step1.ch.defbuffer1)
    -- sweep1
    sweep1.ch.sense = sweep1.ch.SENSE_2WIRE
    sweep1.ch.source.func = sweep1.slot.smu.FUNC_DC_VOLTAGE
    sweep1.ch.trigger.source.linearv(0, 1, numberOfSweeps)
    sweep1.ch.source.autorangev = sweep1.slot.smu.ON
    sweep1.ch.source.limiti = 0.1
    sweep1.ch.source.delay = source_delay
    sweep1.ch.measure.nplc = nplc
    sweep1.ch.measure.autorangei = sweep1.slot.smu.ON
    sweep1.ch.measure.count = measure_count
    sweep1.ch.trigger.measure.i(sweep1.ch.defbuffer1)
    
    print("Configuring trigger models...")
    -- Events used by the leader to start each phase
    sync.bias_start = bias1.src_event
    sync.step_start = bias1.meas_event
    sync.sweep_start = bias1.tm.EVENT_NOTIFY3
    sync.meas_start = bias1.src_event
    sync.step_done = step1.src_event
    sync.sweep_done = sweep1.src_event
    -- TSP-Link lines driven by those events
    -- Events that combine the notifications of other channels and nodes
    sync.meas_done = blend({ node[2].trigger.blender[1] }, { step1.meas_event, sweep1.meas_event })
    
    -- bias1
    bias1.tm.delete(bias1.tm_name)
    bias1.tm.create(bias1.tm_name)
    bias1.tm.addblock.notify(bias1.tm_name, bias1.block_id .. "_bias_start_notify", sync.bias_start)
    bias1.tm.addblock.notify(bias1.tm_name, bias1.block_id .. "_step_start_notify", sync.step_start)
    bias1.tm.addblock.wait(bias1.tm_name, bias1.block_id .. "_waitall_step_done", sync.step_done, bias1.tm.CLEAR_NEVER)
    bias1.tm.addblock.notify(bias1.tm_name, bias1.block_id .. "_sweep_start_notify", sync.sweep_start)
    bias1.tm.addblock.wait(bias1.tm_name, bias1.block_id .. "_waitall_sweep_done", sync.sweep_done, bias1.tm.CLEAR_NEVER)
    bias1.tm.addblock.notify(bias1.tm_name, bias1.block_id .. "_measure_start_notify", sync.meas_start)
    bias1.tm.addblock.measure(bias1.tm_name, bias1.block_id .. "_bias_measure", bias1.ch_id)
    bias1.tm.addblock.wait(bias1.tm_name, bias1.block_id .. "_waitall_measurement", sync.meas_done, bias1.tm.CLEAR_NEVER)
    bias1.tm.addblock.branch.counter(bias1.tm_name, bias1.block_id .. "_loop", bias1.block_id .. "_step_start_notify", numberOfSteps * numberOfSweeps)
    
    -- step1
    step1.tm.delete(step1.tm_name)
    step1.tm.create(step1.tm_name)
    step1.tm.addblock.wait(step1.tm_name, step1.block_id .. "_wait_step_start", sync.step_start, step1.tm.CLEAR_NEVER)
    step1.tm.addblock.branch.once(step1.tm_name, step1.block_id .. "_step_first", step1.block_id .. "_step_step")
    step1.tm.addblock.branch.counter(step1.tm_name, step1.block_id .. "_step_skip_step", step1.block_id .. "_step_done_notify", numberOfSweeps)
    step1.tm.addblock.branch.counter(step1.tm_name, step1.block_id .. "_step_goto_step_step", step1.block_id .. "_step_step", 1)
    step1.tm.addblock.source.action.step(step1.tm_name, step1.block_id .. "_step_step", step1.ch_id)
    step1.tm.addblock.delay.constant(step1.tm_name, step1.block_id .. "_step_delay_sweep", stepToSweepDelay)
    step1.tm.addblock.notify(step1.tm_name, step1.block_id .. "_step_done_notify", step1.src_event)
    step1.tm.addblock.wait(step1.tm_name, step1.block_id .. "_wait_meas_start", sync.meas_start, step1.tm.CLEAR_NEVER)
    step1.tm.addblock.measure(step1.tm_name, step1.block_id .. "_step_measure", step1.ch_id)
    step1.tm.addblock.notify(step1.tm_name, step1.block_id .. "_step_meas_done", step1.meas_event)
    step1.tm.addblock.branch.counter(step1.tm_name, step1.block_id .. "_step_loop", step1.block_id .. "_wait_step_start", numberOfSteps * numberOfSweeps)
    step1.tm.addblock.notify(step1.tm_name, step1.block_id .. "_final_notify", step1.src_event)
    
    -- sweep1
    sweep1.tm.delete(sweep1.tm_name)
    sweep1.tm.create(sweep1.tm_name)
    sweep1.tm.addblock.wait(sweep1.tm_name, sweep1.block_id .. "_wait_sweep_start", sync.sweep_start, sweep1.tm.CLEAR_NEVER)
    sweep1.tm.addblock.source.action.step(sweep1.tm_name, sweep1.block_id .. "_sweep_step", sweep1.ch_id)
    sweep1.tm.addblock.notify(sweep1.tm_name, sweep1.block_id .. "_sweep_done_notify", sweep1.src_event)
    sweep1.tm.addblock.wait(sweep1.tm_name, sweep1.block_id .. "_wait_meas_start", sync.meas_start, sweep1.tm.CLEAR_NEVER)
    sweep1.tm.addblock.measure(sweep1.tm_name, sweep1.block_id .. "_sweep_measure", sweep1.ch_id)
    sweep1.tm.addblock.notify(sweep1.tm_name, sweep1.block_id .. "_sweep_meas_done", sweep1.meas_event)
    sweep1.tm.addblock.branch.counter(sweep1.tm_name, sweep1.block_id .. "_sweep_loop", sweep1.block_id .. "_wait_sweep_start", numberOfSteps * numberOfSweeps)
    
    print("Turning on channels...")
    bias1.ch.source.output = 1
    step1.ch.source.output = 1
    sweep1.ch.source.output = 1
    waitcomplete()
    
    print("Initiating trigger model...")
    sweep1.tm.initiate(sweep1.tm_name)
    step1.tm.initiate(step1.tm_name)
    bias1.tm.initiate(bias1.tm_name)
    
    print("Waiting for trigger model to complete...")
    local all_channels = {
        bias1,
        step1,
        sweep1,
    }
    local function still_running()
        for _, c in ipairs(all_channels) do
            if c.tm.state(c.tm_name) == c.tm.STATE_RUNNING then return true end
        end
        return false
    end
    
    local function severity(sev)
        if sev == 10 then return "INF" end
        if sev == 20 then return "WRN" end
        if sev == 30 then return "ERR" end
        return "UNK"
    end
    
    local function check_errors()
        local id, msg, sev, nid, sec, frac = eventlog.next()
        local found = id ~= 0
        while id ~= 0 do
            print(severity(sev) .. ": " .. "[" .. nid .. "] " .. msg)
            id, msg, sev, nid, sec, frac = eventlog.next()
        end
        return found
    end
    
    while still_running() do
        check_errors()
    end
    waitcomplete()
    
    print("Turning off channels...")
    bias1.ch.source.output = 0
    step1.ch.source.output = 0
    sweep1.ch.source.output = 0
    waitcomplete()
    
    print("Printing results in CSV table (comma-delimited)...")
    print()
    local results = {
        bias1.ch.defbuffer1,
        step1.ch.defbuffer1,
        sweep1.ch.defbuffer1,
    }
    print("Reading Number,bias[1].timestamps,bias[1].CURRENT,step[1].timestamps,step[1].CURRENT,sweep[1].timestamps,sweep[1].CURRENT")
    for row = 1, results[1].n do
        local line = tostring(row)
        for _, buffer in ipairs(results) do
            line = line .. "," .. buffer.timestamps[row] .. "," .. buffer.readings[row]
        end
        print(line)
    end
    
    print()
    print("Complete")
end

Sweep()
