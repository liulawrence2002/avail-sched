from datetime import datetime, timedelta, date, time
import zoneinfo
from typing import List, Dict, Tuple
from models import Event, Participant, AvailabilityItem, SlotResultDto

def generate_candidate_slots_utc(event: Event) -> List[str]:
    """
    Generates UTC ISO strings for candidate slots based on event parameters.
    """
    try:
        tz = zoneinfo.ZoneInfo(event.timezone)
    except Exception:
        tz = zoneinfo.ZoneInfo("UTC")

    start_d = date.fromisoformat(event.start_date)
    end_d = date.fromisoformat(event.end_date)
    
    start_t = time.fromisoformat(event.daily_start_time)
    end_t = time.fromisoformat(event.daily_end_time)

    slots: List[str] = []
    curr_d = start_d

    while curr_d <= end_d:
        dt_start = datetime.combine(curr_d, start_t).replace(tzinfo=tz)
        dt_end = datetime.combine(curr_d, end_t).replace(tzinfo=tz)
        
        curr_slot = dt_start
        step = timedelta(minutes=event.slot_minutes)

        while curr_slot + timedelta(minutes=event.duration_minutes) <= dt_end:
            utc_dt = curr_slot.astimezone(zoneinfo.ZoneInfo("UTC"))
            slots.append(utc_dt.strftime("%Y-%m-%dT%H:%M:%SZ"))
            curr_slot += step

        curr_d += timedelta(days=1)

    return slots

def calculate_results(event: Event, participants: List[Participant]) -> Tuple[int, List[SlotResultDto]]:
    """
    Calculates weighted scores and participant breakdowns for all candidate slots.
    Weights: 1.0 (Yes), 0.5 (Maybe), 0.25 (Bribe/Possible), 0.0 (No).
    """
    candidate_slots = generate_candidate_slots_utc(event)
    respondents = [p for p in participants if p.availabilities]
    respondent_count = len(respondents)

    if not candidate_slots:
        return respondent_count, []

    # Map slot_start_utc -> { participant_name: weight }
    slot_map: Dict[str, Dict[str, float]] = {s: {} for s in candidate_slots}

    for p in respondents:
        for item in p.availabilities:
            if item.slot_start_utc in slot_map:
                slot_map[item.slot_start_utc][p.display_name] = item.weight

    results: List[SlotResultDto] = []

    for slot_utc, weights in slot_map.items():
        yes_count = 0
        maybe_count = 0
        bribe_count = 0
        no_count = 0
        can_attend = []
        cannot_attend = []
        score = 0.0

        for p in respondents:
            w = weights.get(p.display_name, 0.0) # default no response = 0.0
            if w >= 0.9:
                yes_count += 1
                can_attend.append(p.display_name)
                score += 1.0
            elif w >= 0.4:
                maybe_count += 1
                can_attend.append(p.display_name)
                score += 0.5
            elif w > 0.0:
                bribe_count += 1
                can_attend.append(p.display_name)
                score += 0.25
            else:
                no_count += 1
                cannot_attend.append(p.display_name)

        results.append(SlotResultDto(
            slotStartUtc=slot_utc,
            score=round(score, 2),
            percentOfMax=0.0,  # Will normalize below
            yesCount=yes_count,
            maybeCount=maybe_count,
            bribeCount=bribe_count,
            noCount=no_count,
            canAttend=can_attend,
            cannotAttend=cannot_attend
        ))

    # Calculate percentOfMax
    max_score = max((r.score for r in results), default=0.0)
    for r in results:
        if max_score > 0:
            r.percentOfMax = round((r.score / max_score) * 100.0, 1)

    # Sort by score descending
    results.sort(key=lambda x: x.score, reverse=True)

    return respondent_count, results
